//! How the game ran: what its engine says every few seconds, added up over a session, and the last sessions in `reports.json`.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::{fs, time};

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// The first seconds of a world are the loading of it, and do not count.
const WARMS_UP: f64 = 30.0;
/// Less than this says nothing.
const ENOUGH: f64 = 60.0;
const KEPT: usize = 30;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
    /// Seconds since 1970, and how many were measured.
    pub when: u64,
    pub seconds: u64,
    /// The game's own frames a second, and the screen's.
    pub fps: f64,
    pub shown: f64,
    /// The rate of the slowest hundredth of the frames.
    pub low: f64,
    /// The card's memory (MiB): the most in use, and what there was.
    pub used: u64,
    pub room: u64,
    pub version: String,
    pub settings: BTreeMap<String, String>,
}

#[derive(Default)]
pub struct Measure {
    gone: f64,
    seconds: f64,
    frames: f64,
    shown: f64,
    slow: f64,
    used: u64,
    room: u64,
    /// What the first of the two lines about some seconds said: frames a second, those on the screen, the memory.
    half: Option<(f64, f64, [u64; 2])>,
}

fn before<T: std::str::FromStr>(text: &str, word: &str) -> Option<T> {
    text.split_once(word)?.0.rsplit([' ', ',', ';']).find(|t| !t.is_empty())?.parse().ok()
}

fn after(text: &str, word: &str) -> Option<f64> {
    text.split_once(word)?.1.trim_start().split([' ', ',', ';']).next()?.parse().ok()
}

impl Measure {
    pub fn hears(&mut self, line: &str) {
        if let Some((_, said)) = line.split_once("render::frames: ")
            && let Some(fps) = before::<f64>(said, " fps,").filter(|&fps| fps > 0.0)
        {
            // (A second without a picture is a loading screen, or the player was elsewhere.)
            let held_up = after(said, "the longest ").is_none_or(|ms| ms > 1000.0) || said.contains("without the world");
            let memory = [before(said, " of ").unwrap_or(0), before(said, " MiB on the card").unwrap_or(0)];
            self.half = (!held_up).then_some((fps, after(said, "on the screen ").unwrap_or(fps), memory));
        } else if let Some((_, said)) = line.split_once("times between presents over ")
            && let Some((fps, shown, memory)) = self.half.take()
            && let (Some(frames), Some(slow)) = (before::<f64>(said, " frames"), after(said, "99th "))
        {
            let seconds = frames / fps;
            self.gone += seconds;
            if self.gone < WARMS_UP {
                return;
            }
            self.seconds += seconds;
            self.frames += frames;
            self.shown += shown * seconds;
            self.slow += slow * frames;
            self.used = self.used.max(memory[0]);
            self.room = memory[1];
        }
    }

    pub fn report(&self) -> Option<Report> {
        let one = |n: f64| (n * 10.0).round() / 10.0;
        (self.seconds >= ENOUGH).then(|| Report {
            when: time::SystemTime::now().duration_since(time::UNIX_EPOCH).map_or(0, |d| d.as_secs()),
            seconds: self.seconds as u64,
            fps: one(self.frames / self.seconds),
            shown: one(self.shown / self.seconds),
            low: one(1000.0 * self.frames / self.slow.max(1.0)),
            used: self.used,
            room: self.room,
            version: env!("CARGO_PKG_VERSION").into(),
            settings: BTreeMap::new(),
        })
    }
}

fn file() -> PathBuf {
    crate::config::home().join("reports.json")
}

/// The last ones, the newest first.
pub fn list() -> Vec<Report> {
    fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn write(all: &[Report]) -> Result<()> {
    crate::config::write(&file(), &serde_json::to_string_pretty(all)?)
}

pub fn keep(new: Report) -> Result<()> {
    let mut all = list();
    all.insert(0, new);
    all.truncate(KEPT);
    write(&all)
}

pub fn forget() -> Result<()> {
    write(&[])
}

#[test]
fn a_session_is_added_up() {
    let mut m = Measure::default();
    let mut says = |fps: f64, n: u32, longest: u32, slow: f64, screen: &str| {
        m.hears(&format!("2027 INFO x::render::frames: {fps:.1} fps, 25.0 ms a frame, the longest {longest}.0 ms, 2 long{screen}; 5000 of 5226 MiB on the card, 900 beside it"));
        m.hears(&format!("2027 INFO larp_gpu::host: times between presents over {n} frames: shortest 9.0 ms, median 25.0, 95th percentile 30.0, 99th {slow:.1}, longest {longest}.0"));
        m.report()
    };
    assert_eq!(says(10.0, 290, 90, 50.0, ""), None, "it loads");
    assert_eq!(says(40.0, 1200, 90, 50.0, "; on the screen 80.0 fps"), None, "too short");
    assert_eq!(says(1.0, 99, 9000, 50.0, ""), None, "held up");
    assert_eq!(says(120.0, 90000, 9, 9.0, "; without the world"), None, "a menu");
    let r = says(20.0, 600, 90, 100.0, "").unwrap();
    assert_eq!((r.seconds, r.fps, r.shown, r.low, r.used, r.room), (60, 30.0, 50.0, 15.0, 5000, 5226));
}

/// What a log says: `TORNADO_LOG` names it.
#[test]
#[ignore = "needs a log"]
fn a_real_log() {
    let mut m = Measure::default();
    crate::game::plain(&String::from_utf8_lossy(&fs::read(std::env::var("TORNADO_LOG").unwrap()).unwrap())).lines().for_each(|l| m.hears(l));
    println!("{:?}", m.report());
}
