//! Runs the game's engine, a program of its own in the folder `engine`, and reads along what it says.
//!
//! It writes into a file, not to us: the game goes on when Tornado is closed.
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::config::{Config, home};
use crate::reports::{Measure, Report};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Idle,
    /// Microsoft's and NVIDIA's files are fetched.
    Fetching,
    Starting,
    /// Shaders are made.
    Preparing,
    /// The game's program runs; there is no world yet.
    Loading,
    Playing,
    Ended,
    Failed,
}

#[derive(Clone, Debug, Serialize)]
pub struct State {
    pub phase: Phase,
    pub done: u32,
    pub total: u32,
    pub fps: f32,
    pub seconds: u64,
    /// Mods the engine loaded, and those it could not.
    pub loaded: Vec<String>,
    pub refused: Vec<String>,
    /// How many were asked for.
    pub mods: usize,
    /// The last words of one that failed.
    pub why: String,
}

impl State {
    const fn idle() -> Self {
        Self { phase: Phase::Idle, done: 0, total: 0, fps: 0.0, seconds: 0, loaded: Vec::new(), refused: Vec::new(), mods: 0, why: String::new() }
    }

    fn hears(&mut self, line: &str) {
        if let Some((done, total)) = line.strip_prefix("PROGRESS ").and_then(|n| n.split_once('/')) {
            self.phase = Phase::Preparing;
            (self.done, self.total) = (done.trim().parse().unwrap_or(0), total.trim().parse().unwrap_or(0));
        } else if line.contains("Preparing now.") {
            self.phase = Phase::Preparing;
        } else if line.contains("the game's files:") {
            self.phase = Phase::Loading;
        } else if let Some((_, said)) = line.split_once("render::frames: ")
            && let Some(fps) = said.split_once(" fps,").and_then(|(n, _)| n.trim().parse().ok())
        {
            // (With frames generated between the game's, what the screen gets is said too: that is what the player sees.)
            let shown = said.split_once("on the screen ").and_then(|(_, n)| n.split(' ').next()?.parse().ok());
            (self.phase, self.fps) = (Phase::Playing, shown.unwrap_or(fps));
        }
        if let Some((_, name)) = line.split_once("mod_name=") {
            let name = name.split(" path=").next().unwrap_or(name).to_owned();
            if line.contains("mod failed to load") { self.refused.push(name) } else { self.loaded.push(name) }
        }
        if !line.trim().is_empty() && !line.contains(" INFO ") {
            self.why = line.chars().take(400).collect();
        }
    }
}

struct Job(HANDLE);
// SAFETY: a handle is the same in every thread.
unsafe impl Send for Job {}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: ours, once.
        unsafe { CloseHandle(self.0) };
    }
}

pub struct Game {
    state: Mutex<State>,
    job: Mutex<Option<Job>>,
    stopped: Mutex<bool>,
}

pub fn engine() -> PathBuf {
    home().join("engine").join("tornado-engine.exe")
}

pub fn photos() -> PathBuf {
    home().join("photos")
}

pub fn logs() -> PathBuf {
    home().join("logs")
}

/// `12 of 263 MB`.
fn megabytes(line: &str) -> Option<(u32, u32)> {
    let (done, total) = line.trim().strip_suffix(" MB")?.split_once(" of ")?;
    Some((done.parse().ok()?, total.parse().ok()?))
}

/// Without the colours of a terminal.
pub(crate) fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            _ = chars.by_ref().find(char::is_ascii_alphabetic);
        } else if c != '\r' {
            out.push(c);
        }
    }
    out
}

/// Files of others the engine needs, which are not in our package. The engine fetches them from their makers, and checks each.
pub fn missing(nvidia: bool) -> Vec<&'static str> {
    let has = |name: &str| {
        let asked = Command::new(engine().with_file_name("shadermaker.exe")).arg("has").arg(home()).arg(name).creation_flags(CREATE_NO_WINDOW).status();
        asked.is_ok_and(|s| s.success())
    };
    ["direct3d", "nvidia"].into_iter().filter(|name| (*name != "nvidia" || nvidia) && !has(name)).collect()
}

fn command(config: &Config, exe: &Path, prepare: bool, nvidia: bool, helper: Option<&Path>, mods: &[PathBuf]) -> Command {
    let mut c = Command::new(exe);
    c.current_dir(home()).arg(if prepare { "prepare" } else { "play" }).arg(&config.game).arg("--hosted");
    if nvidia {
        c.arg("--nvidia");
    }
    let flag = |on: bool| if on { "1" } else { "0" };
    c.env("VODKA_NATIVE_ROOT", config.cache.join("native"))
        .env("LARP_DATA_DIR", &config.data)
        .env("LARP_CONSOLE", &config.console)
        .env("LARP_RAM_SAVER", flag(config.ram_saver))
        .env("LARP_RAIN_FIX", flag(config.rain_fix))
        .env("LARP_DSTORAGE_CACHE_GB", "100")
        .env("TORNADO_LANGUAGE", &config.language)
        .env("TORNADO_PHOTO", flag(config.photo_mode))
        .env("TORNADO_PHOTOS", photos())
        .env("LARP_DS_TRIGGER_STRENGTH", &config.pad_triggers)
        .env("LARP_DS_TOUCHPAD", &config.pad_touch)
        // (The one RTX 20 and 30 compute fastest. F10 has the others.)
        .env("LARP_DLSS_PRESET", "K");
    // (Without the variable it is on as soon as such a pad is there.)
    if !config.pad_haptics {
        c.env("LARP_DS_HAPTICS", "0");
    }
    if let Some(helper) = helper {
        c.env("TORNADO_FG_HELPER", helper);
    }
    match std::env::join_paths(mods) {
        Ok(list) if !mods.is_empty() => c.env("TORNADO_MODS", list).env("LARP_NO_MODS", "0"),
        _ => c.env("LARP_NO_MODS", "1"),
    };
    if config.resolution != "auto" {
        c.env("LARP_RESOLUTION", &config.resolution);
    }
    // The player's own keys.
    if let Some(keys) = [&config.game, &config.data].map(|f| f.join("bindings.ini")).into_iter().find(|f| f.is_file()) {
        c.env("LARP_MNK_BINDINGS", keys);
    }
    if !config.resizable_bar {
        c.env("LARP_RESIZABLE_BAR", "off");
    }
    c
}

impl Game {
    pub fn new() -> Arc<Self> {
        Arc::new(Self { state: Mutex::new(State::idle()), job: Mutex::new(None), stopped: Mutex::new(false) })
    }

    pub fn state(&self) -> State {
        self.state.lock().unwrap().clone()
    }

    pub fn runs(&self) -> bool {
        matches!(self.state().phase, Phase::Fetching | Phase::Starting | Phase::Preparing | Phase::Loading | Phase::Playing)
    }

    /// Starts it. `tell` hears of every change, and at the end how many seconds were played and how it ran.
    pub fn start(self: &Arc<Self>, config: &Config, prepare: bool, nvidia: bool, helper: Option<&Path>, mods: &[PathBuf], tell: impl Fn(&State, Option<(u64, Option<Report>)>) + Send + 'static) -> Result<()> {
        if self.runs() {
            bail!("it runs already");
        }
        let exe = engine();
        if !exe.is_file() {
            bail!("engine");
        }
        fs::create_dir_all(logs())?;
        fs::create_dir_all(config.cache.join("native"))?;
        let path = logs().join("game.log");
        _ = fs::rename(&path, logs().join("game-before.log"));
        let log = File::create(&path)?;
        let mut command = command(config, &exe, prepare, nvidia, helper, mods);
        command.stdin(Stdio::null()).stdout(log.try_clone()?).stderr(log).creation_flags(CREATE_NO_WINDOW);
        let child = command.spawn().with_context(|| format!("{}", exe.display()))?;
        // SAFETY: a job without a name, and a process of ours. Everything it starts belongs to the job too.
        let job = unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE);
            Job(job)
        };
        *self.job.lock().unwrap() = Some(job);
        *self.stopped.lock().unwrap() = false;
        *self.state.lock().unwrap() = State { phase: Phase::Starting, mods: mods.len(), ..State::idle() };
        let this = self.clone();
        thread::spawn(move || this.follow(child, &path, tell));
        Ok(())
    }

    fn follow(&self, mut child: Child, path: &Path, tell: impl Fn(&State, Option<(u64, Option<Report>)>)) {
        let began = Instant::now();
        let mut played: Option<Instant> = None;
        let (mut at, mut rest, mut measure) = (0, Vec::new(), Measure::default());
        loop {
            let ended = child.try_wait().ok().flatten();
            let mut more = Vec::new();
            if let Ok(mut file) = File::open(path)
                && file.seek(SeekFrom::Start(at)).is_ok()
            {
                at += file.read_to_end(&mut more).unwrap_or(0) as u64;
            }
            rest.extend(more);
            let whole = rest.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
            let text = plain(&String::from_utf8_lossy(&rest.drain(..whole).collect::<Vec<_>>()));
            let now = {
                let mut state = self.state.lock().unwrap();
                text.lines().for_each(|line| {
                    state.hears(line);
                    measure.hears(line);
                });
                if state.phase == Phase::Loading {
                    played.get_or_insert_with(Instant::now);
                }
                state.seconds = played.unwrap_or(began).elapsed().as_secs();
                if let Some(how) = ended {
                    let meant = how.success() || *self.stopped.lock().unwrap();
                    state.phase = if meant { Phase::Ended } else { Phase::Failed };
                }
                state.clone()
            };
            if ended.is_some() {
                *self.job.lock().unwrap() = None;
                tell(&now, Some((played.map_or(0, |p| p.elapsed().as_secs()), measure.report())));
                return;
            }
            tell(&now, None);
            thread::sleep(Duration::from_millis(400));
        }
    }

    /// Fetches what is [`missing`]. Comes back when it is there.
    pub fn fetch(&self, what: &[&str], extra: &[&str], tell: impl Fn(&State)) -> Result<()> {
        if self.runs() {
            bail!("it runs already");
        }
        fs::create_dir_all(logs())?;
        let path = logs().join("fetch.log");
        let log = File::create(&path)?;
        let set = |change: &dyn Fn(&mut State)| {
            let mut state = self.state.lock().unwrap();
            change(&mut state);
            tell(&state);
        };
        set(&|s| *s = State { phase: Phase::Fetching, ..State::idle() });
        let went = (|| {
            for which in extra {
                crate::makers::fetch(which)?;
            }
            if what.is_empty() {
                return Ok(());
            }
            let mut command = Command::new(engine().with_file_name("shadermaker.exe"));
            command.arg("fetch").arg(home()).args(what).stdin(Stdio::null()).stdout(log.try_clone()?).stderr(log).creation_flags(CREATE_NO_WINDOW);
            let mut child = command.spawn()?;
            loop {
                let ended = child.try_wait()?;
                let said = String::from_utf8_lossy(&fs::read(&path).unwrap_or_default()).into_owned();
                if let Some((done, total)) = said.rsplit(['\r', '\n']).find_map(megabytes) {
                    set(&|s| (s.done, s.total) = (done, total));
                }
                match ended {
                    Some(how) if how.success() => return Ok(()),
                    Some(_) => bail!("{}", said.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("fetch").trim()),
                    None => thread::sleep(Duration::from_millis(400)),
                }
            }
        })();
        set(&|s| *s = State::idle());
        went
    }

    pub fn stop(&self) {
        if let Some(job) = &*self.job.lock().unwrap() {
            *self.stopped.lock().unwrap() = true;
            // SAFETY: our job.
            unsafe { TerminateJobObject(job.0, 1) };
        }
    }
}

/// The last lines of the game's log.
pub fn log_end(lines: usize) -> String {
    let text = plain(&String::from_utf8_lossy(&fs::read(logs().join("game.log")).unwrap_or_default()));
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_engine_says_moves_it_on() {
        let mut s = State::idle();
        s.hears("The inputs changed. Preparing now.");
        assert_eq!(s.phase, Phase::Preparing);
        s.hears("PROGRESS 120/480");
        assert_eq!((s.done, s.total), (120, 480));
        s.hears("2027 INFO x::start: the game's files: C:\\G; the player's: D");
        assert_eq!(s.phase, Phase::Loading);
        s.hears("2027 INFO x::render::frames: 47.1 fps, 21.2 ms a frame, the longest 24.6 ms");
        s.hears("2027 INFO x::render::frames: 25.0 fps, 40.0 ms a frame, the longest 44.6 ms; on the screen 50.1 fps; 5000 of 5226 MiB on the card");
        assert_eq!(s.fps, 50.1);
        s.hears("2027 INFO x::render::frames: 47.1 fps, 21.2 ms a frame, the longest 24.6 ms");
        assert_eq!((s.phase, s.fps), (Phase::Playing, 47.1));
        s.hears("2027 INFO x::render::frames: frame 12 took 90 ms");
        s.hears("2027 INFO x::mods: mod loaded mod_name=CalypsoTR path=C:\\m\\CalypsoTR.dll");
        s.hears("2027 WARN x::mods: mod failed to load mod_name=dxgi path=C:\\m error=126");
        assert_eq!((s.loaded.join(","), s.refused.join(",")), ("CalypsoTR".into(), "dxgi".into()));
        s.hears("Missing D:\\x");
        assert_eq!((s.fps, s.why.as_str()), (47.1, "Missing D:\\x"));
        assert_eq!((megabytes("    12 of 263 MB   "), megabytes("  DLSS (263 MB)")), (Some((12, 263)), None));
        assert_eq!(plain("\u{1b}[32m INFO\u{1b}[0m a\r\n"), " INFO a\n");
    }
}
