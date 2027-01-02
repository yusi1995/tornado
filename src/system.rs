//! What the PC is, as far as the game cares.
use std::path::Path;

use serde::Serialize;
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};

#[derive(Serialize, Default)]
pub struct System {
    pub card: String,
    card_memory: u64,
    driver: String,
    pub nvidia: bool,
    processor: String,
    memory: u64,
    memory_free: u64,
    windows: u32,
    disk_free: u64,
}

const DISPLAYS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

/// 617.42 of 32.0.16.1742.
fn nvidia_version(driver: &str) -> Option<String> {
    let parts: Vec<&str> = driver.split('.').collect();
    let [.., a, b] = parts[..] else { return None };
    let digits = format!("{a}{b:0>4}");
    let five = digits.get(digits.len().checked_sub(5)?..)?;
    Some(format!("{}.{}", &five[..3], &five[3..]))
}

/// Microsoft's C++ runtime, which the engine is made for.
pub fn has_runtime() -> bool {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    ["vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll"].iter().all(|f| Path::new(&root).join("System32").join(f).is_file())
}

pub fn look(at: &Path) -> System {
    let mut s = System::default();
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(cards) = machine.open_subkey_with_flags(DISPLAYS, KEY_READ) {
        for name in cards.enum_keys().flatten().filter(|n| n.len() == 4) {
            let Ok(card) = cards.open_subkey_with_flags(&name, KEY_READ) else { continue };
            let memory = card.get_value::<u64, _>("HardwareInformation.qwMemorySize").unwrap_or(0);
            // (The one with the most memory of its own plays.)
            if memory >= s.card_memory {
                s.card = card.get_value("DriverDesc").unwrap_or_default();
                s.driver = card.get_value("DriverVersion").unwrap_or_default();
                s.card_memory = memory;
            }
        }
    }
    s.nvidia = s.card.contains("NVIDIA");
    if s.nvidia && let Some(version) = nvidia_version(&s.driver) {
        s.driver = version;
    }
    if let Ok(key) = machine.open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0") {
        s.processor = key.get_value::<String, _>("ProcessorNameString").unwrap_or_default().trim().to_owned();
    }
    if let Ok(key) = machine.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion") {
        s.windows = key.get_value::<String, _>("CurrentBuildNumber").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    }
    // SAFETY: plain questions with room for the answers.
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            (s.memory, s.memory_free) = (m.ullTotalPhys, m.ullAvailPhys);
        }
        let wide: Vec<u16> = at.to_string_lossy().encode_utf16().chain([0]).collect();
        GetDiskFreeSpaceExW(wide.as_ptr(), &mut s.disk_free, std::ptr::null_mut(), std::ptr::null_mut());
    }
    s
}

#[test]
fn a_driver_is_called_what_nvidia_calls_it() {
    assert_eq!(nvidia_version("32.0.16.1742").as_deref(), Some("617.42"));
    assert_eq!(nvidia_version("31.0.15.5").as_deref(), Some("500.05"));
}
