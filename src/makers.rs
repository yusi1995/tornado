//! AMD's FSR, Intel's XeSS, and dashdogy's MFG-Unlocker for NVIDIA cards that do not generate frames by themselves: fetched from their makers when the player wants one, each file checked.
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::config::home;
use crate::update::{curl, digest, windows};

/// A file: where it goes, and its SHA-256.
type File = (&'static str, &'static str);

const AMD: &str = "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/";
const FSR: [File; 2] = [
    ("fsr/amd_fidelityfx_loader_dx12.dll", "e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb"),
    ("fsr/amd_fidelityfx_upscaler_dx12.dll", "aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace"),
];
const INTEL: &str = "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip";
const INTEL_SUM: &str = "88b8a373f30e33f3558a77a93e634f11b8132fc3047ea1a8edeead32b8471990";
const XESS: [File; 2] = [
    ("xess/libxess.dll", "251659dd84a3e84de67c886a4186e01f3eca49b00641906fe38bb6b807e5d5b7"),
    ("xess/LICENSE.txt", "784be42c39a4a4d03cf85d88e15e59d75828fca773ce45b8dbfffbd7eaf208df"),
];

const UNLOCKER: &str = "https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.8.1/MFGUnlocker-v1.8.1.zip";
const UNLOCKER_SUM: &str = "76c935760981f9870f63d5d0295ae75d4eeb69c97ccc6bdfc32fcdfab414fd1a";
const MFG: [File; 1] = [("mfg/MFGUnlocker.dll", "9e2173a119684b0352f3390cd762905239ffcc23ad52b1011949700c5d1e8fa7")];

/// Whether a card generates the frames asked for only with the unlocker: RTX 20 and 30 any, RTX 40 more than 2x.
pub fn unlocks(card: &str, frames: Option<&str>) -> bool {
    let series = card.split("RTX ").nth(1).and_then(|n| n.get(..2));
    match frames.map(str::trim) {
        Some("2x") => matches!(series, Some("20" | "30")),
        Some("3x" | "4x" | "6x") => matches!(series, Some("20" | "30" | "40")),
        _ => false,
    }
}

pub fn unlocker() -> PathBuf {
    home().join("mfg").join("MFGUnlocker.dll")
}

/// Which of the two a start needs: what is chosen, and FSR for every card that has no DLSS.
pub fn wanted(upscaler: Option<&str>, nvidia: bool) -> Option<&'static str> {
    match upscaler.map(str::trim) {
        Some("xess") => Some("xess"),
        Some("fsr") => Some("fsr"),
        Some("off") => None,
        _ => (!nvidia).then_some("fsr"),
    }
}

/// (Only whether it is there: the player may have put a newer one in place.)
pub fn has(which: &str) -> bool {
    files(which).iter().filter(|(name, _)| name.ends_with(".dll")).all(|(name, _)| home().join(name).is_file())
}

fn files(which: &str) -> &'static [File] {
    match which {
        "fsr" => &FSR,
        "xess" => &XESS,
        _ => &MFG,
    }
}

fn load(address: &str, to: &Path) -> Result<()> {
    let out = curl(address).arg("-o").arg(to).output().context("curl")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}

fn check(file: &Path, sum: &str) -> Result<()> {
    if !digest(file)?.eq_ignore_ascii_case(sum) {
        bail!("SHA-256: {}", file.file_name().unwrap_or_default().to_string_lossy());
    }
    Ok(())
}

pub fn fetch(which: &str) -> Result<()> {
    let folder = home().join("cache-fetch");
    _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder)?;
    let went = (|| {
        let mut ready = Vec::new();
        if which == "fsr" {
            for (name, sum) in &FSR {
                let file = name.rsplit('/').next().unwrap_or(name);
                let to = folder.join(file);
                load(&format!("{AMD}{file}"), &to)?;
                ready.push((to, name, sum));
            }
        } else {
            let (address, sum, inside): (_, _, &[&str]) = match which {
                "xess" => (INTEL, INTEL_SUM, &["bin/libxess.dll", "LICENSE.txt"]),
                _ => (UNLOCKER, UNLOCKER_SUM, &["MFGUnlocker.dll"]),
            };
            let package = folder.join("package.zip");
            load(address, &package)?;
            check(&package, sum)?;
            let out = windows("tar.exe").arg("-xf").arg(&package).arg("-C").arg(&folder).args(inside).output().context("tar")?;
            if !out.status.success() {
                bail!("tar: {}", String::from_utf8_lossy(&out.stderr).trim());
            }
            ready.extend(inside.iter().zip(files(which)).map(|(from, (name, sum))| (folder.join(from), name, sum)));
        }
        // (None is put in place before all are what they should be.)
        for (from, _, sum) in &ready {
            check(from, sum)?;
        }
        for (from, name, _) in ready {
            let to = home().join(name);
            fs::create_dir_all(to.parent().context("folder")?)?;
            fs::rename(from, to)?;
        }
        Ok(())
    })();
    _ = fs::remove_dir_all(&folder);
    went
}

#[test]
fn a_card_without_dlss_has_fsr_and_what_is_chosen_is_fetched() {
    assert_eq!([None, Some("dlss"), Some("fsr"), Some("xess"), Some("off")].map(|u| wanted(u, true)), [None, None, Some("fsr"), Some("xess"), None]);
    assert_eq!([None, Some("dlss"), Some("xess"), Some("off")].map(|u| wanted(u, false)), [Some("fsr"), Some("fsr"), Some("xess"), None]);
    let (laptop, newer) = ("NVIDIA GeForce RTX 3060 Laptop GPU", "NVIDIA GeForce RTX 4070");
    assert_eq!([None, Some("off"), Some("2x"), Some("6x")].map(|f| (unlocks(laptop, f), unlocks(newer, f))), [(false, false), (false, false), (true, false), (true, true)]);
    assert!(!unlocks("NVIDIA GeForce GTX 1080", Some("2x")));
    assert!(FSR.iter().chain(&XESS).chain(&MFG).all(|(_, sum)| sum.len() == 64));
}
