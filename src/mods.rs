//! Mods: programs in the folder `mods` the engine loads into the game. Each is switched on by itself.
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::config::Config;

/// A host that loads the `.asi` files beside it itself.
const HOST: &str = "ViceHook.dll";
/// On until the player says otherwise.
const USUAL: [&str; 3] = ["CalypsoTR.dll", "MenyooDX12.dll", "dxgi.dll"];
/// Menyoo under its other name.
const MENYOO: [&str; 2] = ["MenyooDX12.dll", "dxgi.dll"];
/// Parts of other programs, not mods of the game.
const LEFT_OUT: [&str; 1] = ["winmm.dll"];

#[derive(Serialize)]
pub struct Mod {
    file: String,
    /// What the page calls it: `turkish`, `menyoo`, `vicehook`, or nothing.
    known: &'static str,
    on: bool,
    size: u64,
}

pub fn folder() -> PathBuf {
    crate::config::home().join("mods")
}

fn is(name: &str, other: &str) -> bool {
    name.eq_ignore_ascii_case(other)
}

fn files(folder: &Path) -> Vec<(String, u64)> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| {
        let meta = e.metadata().ok().filter(|m| m.is_file())?;
        Some((e.file_name().into_string().ok()?, meta.len()))
    });
    let mut all: Vec<_> = all.filter(|(n, _)| [".dll", ".asi"].iter().any(|e| n.to_ascii_lowercase().ends_with(e))).filter(|(n, _)| !LEFT_OUT.iter().any(|l| is(n, l))).collect();
    if all.iter().any(|(n, _)| is(n, HOST)) {
        all.retain(|(n, _)| !n.to_ascii_lowercase().ends_with(".asi"));
    }
    all.sort_by_key(|(n, _)| (USUAL.iter().position(|u| is(n, u)).unwrap_or(9), n.to_ascii_lowercase()));
    all
}

/// Those that are on. Menyoo is loaded once, even if it is there under both names.
fn on(config: &Config, there: &[(String, u64)]) -> Vec<String> {
    let usual = || USUAL.iter().map(ToString::to_string).collect();
    let wanted: Vec<String> = config.mods.clone().unwrap_or_else(usual);
    let mut menyoo = false;
    there.iter().map(|(n, _)| n).filter(|n| wanted.iter().any(|w| is(w, n))).filter(|n| !MENYOO.iter().any(|m| is(n, m)) || !std::mem::replace(&mut menyoo, true)).cloned().collect()
}

pub fn list(config: &Config) -> Vec<Mod> {
    let there = files(&folder());
    let on = on(config, &there);
    let known = |n: &str| match n.to_ascii_lowercase().as_str() {
        "calypsotr.dll" => "turkish",
        "menyoodx12.dll" | "dxgi.dll" => "menyoo",
        "vicehook.dll" => "vicehook",
        _ => "",
    };
    there.into_iter().map(|(file, size)| Mod { known: known(&file), on: on.contains(&file), file, size }).collect()
}

/// What the engine is given.
pub fn chosen(config: &Config) -> Vec<PathBuf> {
    on(config, &files(&folder())).into_iter().map(|n| folder().join(n)).collect()
}

#[test]
fn the_usual_ones_are_on_until_the_player_chooses() {
    let folder = std::env::temp_dir().join("tornado-mods");
    fs::create_dir_all(&folder).unwrap();
    for name in ["winmm.dll", "ViceHook.dll", "a.asi", "dxgi.dll", "MenyooDX12.dll", "calypsotr.dll", "x.txt"] {
        fs::write(folder.join(name), "x").unwrap();
    }
    let there = files(&folder);
    assert_eq!(there.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["calypsotr.dll", "MenyooDX12.dll", "dxgi.dll", "ViceHook.dll"]);
    let mut config = Config::default();
    assert_eq!(on(&config, &there), ["calypsotr.dll", "MenyooDX12.dll"]);
    config.mods = Some(vec!["ViceHook.dll".into(), "gone.dll".into()]);
    assert_eq!(on(&config, &there), ["ViceHook.dll"]);
}
