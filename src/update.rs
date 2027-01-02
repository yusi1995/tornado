//! New versions, from Tornado's own releases on GitHub.
//!
//! What came is compared with the release's `SHA256SUMS.txt`, and only files this program knows are put in place. The ones before are kept until the
//! next start, and come back if anything goes wrong. Windows' own `curl` and `tar` fetch and unpack.
use std::fs;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

const LATEST: &str = "https://api.github.com/repos/yusi1995/tornado/releases/latest";
const ALL: &str = "https://api.github.com/repos/yusi1995/tornado/releases?per_page=30";
/// The first that can be gone back to: those before were another program.
const FIRST: [u32; 3] = [1, 0, 0];
/// Where files of a release come from, and nowhere else.
const FILES: &str = "https://github.com/yusi1995/tornado/releases/download/";
const PACKAGE: &str = "Tornado-win64.zip";
const SUMS: &str = "SHA256SUMS.txt";
/// The program itself. Without it there is no package.
pub const PROGRAM: &str = "Tornado.exe";
/// Everything a package may bring.
const KNOWN: [&str; 14] = [
    PROGRAM,
    "LICENSE",
    "OKU-BENI.txt",
    "engine/tornado-engine.exe",
    "engine/hustler.exe",
    "engine/hustler_game.dll",
    "engine/shadermaker.exe",
    "engine/packtool.exe",
    "engine/LICENSE",
    "engine/NOTICE.md",
    "engine/CREDITS.md",
    "engine/CHANGELOG.md",
    "engine/THIRD-PARTY-LICENSES.txt",
    "engine/OFL-SofiaSans.txt",
];

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Release {
    pub version: String,
    /// What is new, as its author wrote it.
    pub notes: String,
    package: String,
    sums: String,
    pub size: u64,
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.trim().trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse().ok();
    let three = [next()?, next()?, next()?];
    parts.next().is_none().then_some(three)
}

/// The release GitHub describes, if it is newer than `than`.
fn newer(said: &Value, than: &str) -> Option<Release> {
    let than = numbers(than)?;
    release(said, |version| version > than)
}

/// Those GitHub describes that are older than `than`, the newest first.
fn before(said: &Value, than: &str) -> Vec<Release> {
    let Some(than) = numbers(than) else { return Vec::new() };
    let mut all: Vec<_> = said.as_array().into_iter().flatten().filter(|r| r["draft"] != true).filter_map(|r| release(r, |v| v < than && v >= FIRST)).collect();
    all.sort_by_key(|r| std::cmp::Reverse(numbers(&r.version)));
    all
}

fn release(said: &Value, wanted: impl Fn([u32; 3]) -> bool) -> Option<Release> {
    let version = said["tag_name"].as_str()?.trim_start_matches('v').to_owned();
    if !wanted(numbers(&version)?) {
        return None;
    }
    let file = |name: &str| said["assets"].as_array()?.iter().find(|a| a["name"] == name && a["browser_download_url"].as_str().is_some_and(|u| u.starts_with(FILES)));
    let address = |a: &Value| a["browser_download_url"].as_str().map(str::to_owned);
    let package = file(PACKAGE)?;
    Some(Release {
        version,
        notes: said["body"].as_str().unwrap_or_default().chars().take(6000).collect(),
        package: address(package)?,
        sums: address(file(SUMS)?)?,
        size: package["size"].as_u64()?,
    })
}

pub fn windows(tool: &str) -> Command {
    let root = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    let mut command = Command::new(root.join("System32").join(tool));
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

pub fn curl(address: &str) -> Command {
    let mut c = windows("curl.exe");
    c.args(["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15", "-A", "Tornado", address]);
    c
}

fn text(address: &str) -> Result<String> {
    let out = curl(address).args(["--max-time", "30"]).output().context("curl")?;
    if !out.status.success() {
        bail!("GitHub: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Asks GitHub for a newer version.
pub fn look() -> Result<Option<Release>> {
    Ok(newer(&serde_json::from_str(&text(LATEST)?)?, env!("CARGO_PKG_VERSION")))
}

/// Asks GitHub for the versions before this one.
pub fn older() -> Result<Vec<Release>> {
    Ok(before(&serde_json::from_str(&text(ALL)?)?, env!("CARGO_PKG_VERSION")))
}

pub fn digest(file: &Path) -> Result<String> {
    let (mut file, mut sum, mut piece) = (fs::File::open(file)?, Sha256::new(), vec![0; 1 << 20]);
    loop {
        match file.read(&mut piece)? {
            0 => return Ok(sum.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            n => sum.update(&piece[..n]),
        }
    }
}

/// What the list says a file has to be.
fn listed<'a>(sums: &'a str, name: &str) -> Option<&'a str> {
    sums.lines().filter_map(|l| l.trim().split_once(char::is_whitespace)).find(|(_, n)| n.trim().trim_start_matches('*') == name).map(|(sum, _)| sum)
}

/// Puts the known files of `from` in place below `home`. What was there goes to `before`, and comes back if it does not work.
fn place(from: &Path, home: &Path, before: &Path) -> Result<()> {
    if !from.join(PROGRAM).is_file() {
        bail!("{PACKAGE}: {PROGRAM}?");
    }
    let mut done: Vec<(&str, bool)> = Vec::new();
    let mut step = |name: &'static str| -> Result<()> {
        let (new, now, old) = (from.join(name), home.join(name), before.join(name));
        if !new.is_file() {
            return Ok(());
        }
        fs::create_dir_all(now.parent().unwrap_or(home))?;
        fs::create_dir_all(old.parent().unwrap_or(before))?;
        // (A program that runs cannot be written, but it can be called something else.)
        let had = now.exists();
        if had {
            fs::rename(&now, &old).with_context(|| name.to_owned())?;
        }
        done.push((name, had));
        fs::rename(&new, &now).with_context(|| name.to_owned())
    };
    // (The program last: until then the one that runs is the one that is there.)
    let went = KNOWN[1..].iter().chain(&KNOWN[..1]).try_for_each(|name| step(name));
    if went.is_err() {
        for (name, had) in done.into_iter().rev() {
            let now = home.join(name);
            _ = fs::remove_file(&now);
            if had {
                _ = fs::rename(before.join(name), now);
            }
        }
    }
    went
}

fn folder() -> PathBuf {
    crate::config::home().join("update")
}

/// Fetches a release and puts it in place. `tell` hears how much of it is there.
pub fn install(release: &Release, tell: impl Fn(u64)) -> Result<()> {
    let folder = folder();
    _ = fs::remove_dir_all(&folder);
    let files = folder.join("files");
    fs::create_dir_all(&files)?;
    let sums = text(&release.sums)?;
    let package = folder.join(PACKAGE);
    let mut child = curl(&release.package).arg("-o").arg(&package).spawn().context("curl")?;
    let ended = loop {
        if let Some(ended) = child.try_wait()? {
            break ended;
        }
        tell(fs::metadata(&package).map_or(0, |m| m.len()));
        std::thread::sleep(Duration::from_millis(250));
    };
    if !ended.success() {
        bail!("curl: {ended}");
    }
    let Some(wanted) = listed(&sums, PACKAGE) else { bail!("{SUMS}: {PACKAGE}?") };
    if !digest(&package)?.eq_ignore_ascii_case(wanted) {
        bail!("SHA-256: {PACKAGE}");
    }
    let out = windows("tar.exe").arg("-xf").arg(&package).arg("-C").arg(&files).output().context("tar")?;
    if !out.status.success() {
        bail!("tar: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    place(&files, &crate::config::home(), &folder.join("before"))
}

/// What the last one left. (The version before may take a moment to end.)
pub fn tidy() {
    for _ in 0..20 {
        if !folder().exists() || fs::remove_dir_all(folder()).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn said(tag: &str, from: &str) -> Value {
        let file = |name: &str| json!({"name": name, "size": 7, "browser_download_url": format!("{from}{tag}/{name}")});
        json!({"tag_name": tag, "body": "new", "assets": [file(SUMS), file(PACKAGE)]})
    }

    #[test]
    fn only_a_newer_release_of_ours_counts() {
        assert_eq!(newer(&said("v3.0.10", FILES), "3.0.9").unwrap().version, "3.0.10");
        for (tag, from) in [("v3.0.9", FILES), ("v2.9.9", FILES), ("v3.1", FILES), ("v3.1.0", "https://example.com/")] {
            assert_eq!(newer(&said(tag, from), "3.0.9"), None, "{tag} {from}");
        }
        // (Tornado 2's package has another name.)
        assert_eq!(newer(&json!({"tag_name": "v4.0.0", "assets": []}), "3.0.0"), None);
    }

    #[test]
    fn older_ones_of_this_program_can_be_gone_back_to() {
        let all = json!([said("v1.2.0", FILES), said("v1.0.0", FILES), said("v1.1.0", FILES), said("v0.9.0", FILES), said("v1.0.5", "https://example.com/")]);
        let found: Vec<_> = before(&all, "1.2.0").into_iter().map(|r| r.version).collect();
        assert_eq!(found, ["1.1.0", "1.0.0"]);
    }

    #[test]
    fn a_sum_is_found_by_its_whole_name() {
        let sums = "aa  Other-Tornado-win64.zip\nbb *Tornado-win64.zip\n";
        assert_eq!((listed(sums, PACKAGE), listed(sums, "x")), (Some("bb"), None));
    }

    #[test]
    fn known_files_are_put_in_place_or_all_stays() {
        let root = std::env::temp_dir().join("tornado-update");
        _ = fs::remove_dir_all(&root);
        let (from, home, before) = (root.join("new"), root.join("home"), root.join("before"));
        let write = |folder: &Path, name: &str, text: &str| {
            fs::create_dir_all(folder.join(name).parent().unwrap()).unwrap();
            fs::write(folder.join(name), text).unwrap();
        };
        let read = |name: &str| fs::read_to_string(home.join(name)).unwrap_or_default();
        write(&home, PROGRAM, "old");
        write(&home, "tornado.json", "mine");
        write(&from, "engine/LICENSE", "x");
        assert!(place(&from, &home, &before).is_err(), "without the program");
        for name in [PROGRAM, "engine/hustler.exe", "tornado.json", "mods/x.dll"] {
            write(&from, name, "new");
        }
        place(&from, &home, &before).unwrap();
        assert_eq!((read(PROGRAM).as_str(), read("engine/hustler.exe").as_str(), read("tornado.json").as_str()), ("new", "new", "mine"));
        assert!(!home.join("mods").exists());
        // One that cannot be moved away: the others come back. (A folder is where the old program is to go.)
        write(&from, PROGRAM, "newer");
        write(&from, "engine/hustler.exe", "newer");
        fs::remove_file(before.join(PROGRAM)).unwrap();
        fs::create_dir_all(before.join(PROGRAM).join("x")).unwrap();
        assert!(place(&from, &home, &before).is_err());
        assert_eq!((read(PROGRAM).as_str(), read("engine/hustler.exe").as_str()), ("new", "new"));
    }
}
