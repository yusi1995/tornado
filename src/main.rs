//! Tornado: picks the game's folder and settings, keeps its saves and starts it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod config;
mod game;
mod makers;
mod mods;
mod reports;
mod saves;
mod settings;
mod system;
mod update;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::{IconExtWindows, WindowExtWindows};
use tao::window::{Icon, WindowBuilder};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SW_RESTORE, SetForegroundWindow, ShowWindow};
use wry::http::Response;
use wry::{WebContext, WebViewBuilder};

use config::Config;
use game::Game;

const NAME: &str = "Tornado";

/// What is run in the page.
enum Script {
    Run(String),
    /// How large the page is.
    Zoom(f64),
    /// The newer version runs already.
    Leave,
}

/// As large as the player wants the page.
fn size(config: &Config) -> f64 {
    f64::from(config.zoom.clamp(75, 150)) / 100.0
}

struct Tornado {
    config: Mutex<Config>,
    game: Arc<Game>,
    /// A newer version, once GitHub was asked.
    newer: Mutex<Option<update::Release>>,
    page: EventLoopProxy<Script>,
}

impl Tornado {
    fn tell(&self, name: &str, value: &Value) {
        _ = self.page.send_event(Script::Run(format!("tornado.hears({},{value})", json!(name))));
    }

    fn settings_file(&self) -> PathBuf {
        saves::folder(&self.config.lock().unwrap().data).join("settings.ini")
    }

    fn all(&self) -> Value {
        let config = self.config.lock().unwrap().clone();
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "config": config,
            "problem": config.game_problem(),
            "engine": game::engine().is_file(),
            "settings": settings::read(&self.settings_file()),
            "system": system::look(&config.cache),
            "game": self.game.state(),
            "mods": mods::list(&config),
            "reports": reports::list(),
            "newer": *self.newer.lock().unwrap(),
        })
    }

    fn answer(self: &Arc<Self>, what: &str, with: &Value) -> Result<Value> {
        let text = |name: &str| with[name].as_str().map(str::to_owned).ok_or_else(|| anyhow!("{name}?"));
        match what {
            "all" => {}
            "configure" => {
                let mut config = self.config.lock().unwrap();
                let mut now = serde_json::to_value(&*config)?;
                for (key, value) in with.as_object().into_iter().flatten() {
                    now[key] = value.clone();
                }
                let new: Config = serde_json::from_value(now)?;
                new.save()?;
                if new.zoom != config.zoom {
                    _ = self.page.send_event(Script::Zoom(size(&new)));
                }
                *config = new;
            }
            "set" => {
                let values: BTreeMap<String, String> = serde_json::from_value(with.clone())?;
                settings::write(&self.settings_file(), &values)?;
            }
            "pick" => {
                let which = text("which")?;
                let Some(folder) = rfd::FileDialog::new().pick_folder() else { return Ok(Value::Null) };
                return self.answer("configure", &json!({ which: folder }));
            }
            "play" | "prepare" => {
                let config = self.config.lock().unwrap().clone();
                if let Some(problem) = config.game_problem() {
                    bail!("game-{problem}");
                }
                if !system::has_runtime() {
                    bail!("runtime");
                }
                config.save()?;
                let system::System { nvidia, card, .. } = system::look(&config.cache);
                let mut missing = if game::engine().is_file() { game::missing(nvidia) } else { Vec::new() };
                let chosen = settings::read(&self.settings_file());
                let chosen = |key: &str| chosen.get(key).map(String::as_str);
                let unlocks = what == "play" && nvidia && makers::unlocks(&card, chosen("frame_generation"));
                let wanted = [makers::wanted(chosen("upscaler"), nvidia), unlocks.then_some("mfg")];
                let extra: Vec<&str> = wanted.into_iter().flatten().filter(|which| what == "play" && !makers::has(which)).collect();
                missing.extend(&extra);
                if !missing.is_empty() {
                    // (The page asks the player first: they come from others, under their terms.)
                    if with["fetch"] != true {
                        return Ok(json!({ "missing": missing }));
                    }
                    missing.retain(|name| !extra.contains(name));
                    self.game.fetch(&missing, &extra, |state| self.tell("game", &json!(state)))?;
                }
                if what == "play" {
                    saves::keep(&config.data, "play")?;
                }
                let this = self.clone();
                let mut played = settings::read(&self.settings_file());
                played.extend([("resolution".to_owned(), config.resolution.clone()), ("console".to_owned(), config.console.clone())]);
                // (`bare`: once without mods, whatever is on.)
                let chosen = if what == "play" && with["bare"] != true { mods::chosen(&config) } else { Vec::new() };
                let helper = unlocks.then(makers::unlocker);
                self.game.start(&config, what == "prepare", nvidia, helper.as_deref(), &chosen, move |state, ended| {
                    let over = ended.is_some();
                    if let Some((seconds, report)) = ended {
                        let mut config = this.config.lock().unwrap();
                        config.played += seconds;
                        _ = config.save();
                        drop(config);
                        if let Some(mut report) = report {
                            report.settings = played.clone();
                            _ = reports::keep(report);
                        }
                    }
                    this.tell("game", &json!(state));
                    if over {
                        this.tell("all", &this.all());
                    }
                })?;
                return Ok(json!(self.game.state()));
            }
            "stop" => {
                self.game.stop();
                return Ok(Value::Null);
            }
            "look" => {
                *self.newer.lock().unwrap() = update::look()?;
            }
            "update" => {
                if self.game.runs() {
                    bail!("runs");
                }
                // (`version`: one of the older ones, which the player chose.)
                let new = match with["version"].as_str() {
                    Some(version) => update::older()?.into_iter().find(|r| r.version == version),
                    None => self.newer.lock().unwrap().clone(),
                };
                let Some(new) = new else { bail!("?") };
                update::install(&new, |there| self.tell("update", &json!({ "done": there, "total": new.size })))?;
                std::process::Command::new(config::home().join(update::PROGRAM)).arg("--updated").spawn()?;
                _ = self.page.send_event(Script::Leave);
                return Ok(Value::Null);
            }
            "older" => return Ok(json!(update::older()?)),
            "forget" => reports::forget()?,
            "saves" | "keep" | "back" => {
                let data = self.config.lock().unwrap().data.clone();
                if what == "keep" {
                    saves::keep(&data, "hand")?;
                }
                if what == "back" {
                    if self.game.runs() {
                        bail!("runs");
                    }
                    saves::back_to(&data, &text("name")?)?;
                }
                return Ok(json!(saves::list(&data)));
            }
            "log" => return Ok(json!(game::log_end(400))),
            "open" => {
                let config = self.config.lock().unwrap().clone();
                let folder = match text("which")?.as_str() {
                    // (Microsoft's own address of its newest.)
                    "runtime" => "https://aka.ms/vs/17/release/vc_redist.x64.exe".into(),
                    "saves" => saves::folder(&config.data),
                    "logs" => game::logs(),
                    "photos" => {
                        std::fs::create_dir_all(game::photos())?;
                        game::photos()
                    }
                    "mods" => {
                        std::fs::create_dir_all(mods::folder())?;
                        mods::folder()
                    }
                    "licenses" => game::engine().with_file_name(""),
                    "game" => config.game,
                    _ => bail!("which?"),
                };
                std::process::Command::new("explorer.exe").arg(folder).spawn()?;
                return Ok(Value::Null);
            }
            _ => bail!("{what}?"),
        }
        Ok(self.all())
    }

    /// A call of the page's: `{id, what, with}`. It may take its time.
    fn asked(self: &Arc<Self>, message: &str) {
        let Ok(call) = serde_json::from_str::<Value>(message) else { return };
        let this = self.clone();
        thread::spawn(move || {
            let (good, value) = match this.answer(call["what"].as_str().unwrap_or_default(), &call["with"]) {
                Ok(value) => (true, value),
                Err(why) => (false, json!(format!("{why:#}"))),
            };
            _ = this.page.send_event(Script::Run(format!("tornado.answered({},{good},{value})", call["id"])));
        });
    }
}

/// The page and its parts are in the program.
fn part(path: &str) -> Option<(&'static [u8], &'static str)> {
    Some(match path {
        "/" | "/index.html" => (include_bytes!("../ui/index.html"), "text/html; charset=utf-8"),
        "/style.css" => (include_bytes!("../ui/style.css"), "text/css"),
        "/main.js" => (include_bytes!("../ui/main.js"), "text/javascript"),
        "/storm.js" => (include_bytes!("../ui/storm.js"), "text/javascript"),
        "/options.js" => (include_bytes!("../ui/options.js"), "text/javascript"),
        "/words.js" => (include_bytes!("../ui/words.js"), "text/javascript"),
        "/mark.svg" => (include_bytes!("../ui/mark.svg"), "image/svg+xml"),
        "/fonts/text.woff2" => (include_bytes!("../ui/fonts/text.woff2"), "font/woff2"),
        "/fonts/text-ext.woff2" => (include_bytes!("../ui/fonts/text-ext.woff2"), "font/woff2"),
        "/fonts/sign.woff2" => (include_bytes!("../ui/fonts/sign.woff2"), "font/woff2"),
        "/fonts/sign-ext.woff2" => (include_bytes!("../ui/fonts/sign-ext.woff2"), "font/woff2"),
        _ => return None,
    })
}

/// Only one of us: another one shows its window.
fn alone() -> bool {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    // SAFETY: names that end; the mutex is kept until we go.
    unsafe {
        // (After an update the one before is just going.)
        for _ in 0..if std::env::args().any(|a| a == "--updated") { 40 } else { 1 } {
            let ours = CreateMutexW(std::ptr::null(), 0, wide("Tornado-one").as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS {
                return true;
            }
            CloseHandle(ours);
            thread::sleep(std::time::Duration::from_millis(250));
        }
        let other = FindWindowW(std::ptr::null(), wide(NAME).as_ptr());
        if !other.is_null() {
            ShowWindow(other, SW_RESTORE);
            SetForegroundWindow(other);
        }
    }
    false
}

fn run() -> Result<()> {
    thread::spawn(update::tidy);
    let events = EventLoopBuilder::<Script>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title(NAME)
        .with_inner_size(LogicalSize::new(1240.0, 780.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0))
        .with_background_color((26, 40, 45, 255))
        .with_window_icon(Icon::from_resource(1, None).ok())
        .build(&events)?;
    // The bar Windows draws gets the sky's colour (Windows 11; others leave it).
    for (attribute, colour) in [(35u32, 0x0031_2a1bu32), (36, 0x00dd_eef4), (34, 0x0031_2a1b)] {
        // SAFETY: our window, and a number as large as is said.
        unsafe { DwmSetWindowAttribute(window.hwnd() as _, attribute, (&raw const colour).cast(), 4) };
    }
    let tornado = Arc::new(Tornado { config: Mutex::new(Config::load()), game: Game::new(), newer: Mutex::new(None), page: events.create_proxy() });
    let asked = tornado.clone();
    let mut context = WebContext::new(Some(config::home().join("cache").join("window")));
    let page = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("tornado".into(), |_, request| {
            let (status, (body, kind)) = part(request.uri().path()).map_or((404, (&b""[..], "text/plain")), |p| (200, p));
            Response::builder().status(status).header("Content-Type", kind).body(Cow::Borrowed(body)).unwrap()
        })
        .with_background_color((26, 40, 45, 255))
        .with_ipc_handler(move |request| asked.asked(request.body()))
        // Nothing but our own page opens in here.
        .with_navigation_handler(|to| to.starts_with("tornado:") || to.starts_with("http://tornado.") || to.starts_with("https://tornado."))
        .with_url("tornado://app/")
        .build(&window)?;
    _ = page.zoom(size(&tornado.config.lock().unwrap()));
    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _ = &context;
        match event {
            Event::UserEvent(Script::Run(script)) => _ = page.evaluate_script(&script),
            Event::UserEvent(Script::Zoom(size)) => _ = page.zoom(size),
            Event::UserEvent(Script::Leave) => *flow = ControlFlow::Exit,
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            _ => {}
        }
    })
}

fn main() {
    if alone() && let Err(why) = run() {
        rfd::MessageDialog::new().set_title(NAME).set_description(format!("{why:#}")).set_level(rfd::MessageLevel::Error).show();
    }
}
