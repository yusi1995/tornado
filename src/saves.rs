//! Copies of the player's saves, and the way back to one.
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};

use anyhow::{Context, Result, bail};
use serde::Serialize;

/// The game's number, by which its folder in the player's data is called.
pub const TITLE: &str = "7952987A";
/// So many copies made before a game are kept.
const KEPT: usize = 12;
const MARK: &str = "-play";

#[derive(Serialize)]
pub struct Copy {
    /// Its folder, from the game's own one on.
    name: String,
    /// Seconds since 1970.
    when: u64,
    size: u64,
    /// Why: `play`, `hand`, `before` (going back to another one), or `old` (Tornado 2's).
    why: &'static str,
}

#[derive(Serialize)]
pub struct Saves {
    /// How many are there now, when the last one was made, and how large they are.
    count: usize,
    when: u64,
    size: u64,
    copies: Vec<Copy>,
}

pub fn folder(data: &Path) -> PathBuf {
    data.join(TITLE)
}

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs()
}

fn walk(folder: &Path, each: &mut dyn FnMut(&Path, &fs::Metadata)) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() { walk(&entry.path(), each) } else { each(&entry.path(), &meta) }
    }
}

fn measure(folder: &Path) -> (u64, u64) {
    let (mut size, mut when) = (0, 0);
    walk(folder, &mut |_, meta| {
        size += meta.len();
        when = when.max(meta.modified().map_or(0, seconds));
    });
    (size, when)
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let there = to.join(entry.file_name());
        if entry.file_type()?.is_dir() { copy(&entry.path(), &there)? } else { _ = fs::copy(entry.path(), there)? }
    }
    Ok(())
}

/// Slots of the story: the folders the game calls SARC and a number.
fn slots(saves: &Path) -> usize {
    let under = |f: PathBuf| fs::read_dir(f).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let all = under(saves.into()).into_iter().flat_map(under).flat_map(under);
    all.filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("SARC"))).count()
}

pub fn list(data: &Path) -> Saves {
    let (home, now) = (folder(data), folder(data).join("saves"));
    let mut copies = Vec::new();
    let names = |f: &Path| fs::read_dir(f).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>();
    for name in names(&home.join("tornado-copies")) {
        let Some(when) = name.split('-').next().and_then(|n| n.parse().ok()) else { continue };
        let why = if name.ends_with(MARK) { "play" } else if name.ends_with("-before") { "before" } else { "hand" };
        copies.push(Copy { size: measure(&home.join("tornado-copies").join(&name)).0, name: format!("tornado-copies/{name}"), when, why });
    }
    for name in names(&home) {
        let Some(when) = name.strip_prefix("saves-backup-v1-").and_then(|n| n.parse::<u64>().ok()) else { continue };
        if home.join(&name).join("saves").is_dir() {
            copies.push(Copy { size: measure(&home.join(&name)).0, name, when: when / 1_000_000_000, why: "old" });
        }
    }
    copies.sort_by_key(|c| std::cmp::Reverse(c.when));
    let (size, when) = measure(&now);
    Saves { count: slots(&now), when, size, copies }
}

/// Makes a copy. Without saves there is nothing to do.
pub fn keep(data: &Path, why: &str) -> Result<()> {
    let (home, now) = (folder(data), folder(data).join("saves"));
    if !now.is_dir() {
        return Ok(());
    }
    let copies = home.join("tornado-copies");
    // (Two within a second: the later one is called after the next.)
    let first = seconds(SystemTime::now());
    let name = (first..).map(|n| format!("{n}-{why}")).find(|name| !copies.join(name).exists()).unwrap_or_default();
    let half = copies.join(format!("half-{name}"));
    if half.exists() {
        fs::remove_dir_all(&half)?;
    }
    copy(&now, &half.join("saves")).context("saves")?;
    fs::rename(&half, copies.join(&name))?;
    let mut old: Vec<_> = fs::read_dir(&copies)?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(MARK)).collect();
    old.sort();
    for name in old.iter().rev().skip(KEPT) {
        _ = fs::remove_dir_all(copies.join(name));
    }
    Ok(())
}

/// Goes back to a copy, after one of what is there now.
pub fn back_to(data: &Path, name: &str) -> Result<()> {
    if !list(data).copies.iter().any(|c| c.name == name) {
        bail!("no such copy");
    }
    let home = folder(data);
    let (now, next, last) = (home.join("saves"), home.join("saves.next"), home.join("saves.last"));
    for left in [&next, &last] {
        if left.exists() {
            fs::remove_dir_all(left)?;
        }
    }
    copy(&home.join(name).join("saves"), &next)?;
    keep(data, "before")?;
    if now.exists() {
        fs::rename(&now, &last)?;
    }
    if let Err(why) = fs::rename(&next, &now) {
        _ = fs::rename(&last, &now);
        return Err(why.into());
    }
    _ = fs::remove_dir_all(&last);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_can_go_back_and_back_again() {
        let data = std::env::temp_dir().join("tornado-saves");
        _ = fs::remove_dir_all(&data);
        let slot = folder(&data).join("saves/1/2/SARC0001~x");
        fs::create_dir_all(&slot).unwrap();
        fs::write(slot.join("a"), "first").unwrap();
        keep(&data, "hand").unwrap();
        let first = list(&data).copies[0].name.clone();
        fs::write(slot.join("a"), "second").unwrap();
        fs::write(slot.join("b"), "new").unwrap();
        assert!(back_to(&data, "../elsewhere").is_err());
        std::thread::sleep(Duration::from_millis(1100));
        back_to(&data, &first).unwrap();
        assert_eq!((fs::read_to_string(slot.join("a")).unwrap().as_str(), slot.join("b").exists()), ("first", false));
        let all = list(&data);
        assert_eq!((all.count, all.copies.len(), all.copies[0].why), (1, 2, "before"));
        back_to(&data, &all.copies[0].name).unwrap();
        assert_eq!(fs::read_to_string(slot.join("b")).unwrap(), "new");
    }
}
