// Quitter - Rust backend for the shared Qt Quick window.
// Date: 01/01/2027
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![allow(unsafe_op_in_unsafe_fn)]
mod engine;
#[cfg(windows)]
#[allow(dead_code)]
mod icons;
mod model;
#[cfg(windows)]
mod platform;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod platform;
#[cfg(windows)]
mod runtime;

use engine::{Action, State};
use model::{App, Config};
use qtbridge::{QApp, qobject};
use serde_json::{Value, json};
#[cfg(windows)]
use std::ptr::{null, null_mut};
use std::{
    cell::RefCell,
    collections::HashMap,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
};
#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, System::Threading::*, UI::WindowsAndMessaging::*,
};
#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn preview() -> bool {
    cfg!(target_os = "macos") || std::env::args_os().any(|a| a == "--preview")
}
fn profile() -> PathBuf {
    if preview() {
        return std::env::temp_dir()
            .join(format!("QuitterPreview-{}", std::process::id()))
            .join("regles.json");
    }
    #[cfg(windows)]
    return PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA"))
        .join("QuitterLocal/Quitter/regles.json");
    #[cfg(target_os = "macos")]
    return PathBuf::from(std::env::var_os("HOME").expect("HOME"))
        .join("Library/Application Support/Quitter/regles.json");
}

// Local file URLs keep Qt's network loader out of the tray and list.
struct ImageFiles {
    dir: PathBuf,
    files: Vec<PathBuf>,
    logo: String,
}
impl ImageFiles {
    fn new() -> std::io::Result<Self> {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("Quitter-{}-{nonce}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let mut files = Self {
            dir,
            files: vec![],
            logo: String::new(),
        };
        files.logo = files.put("ico", include_bytes!("../resources/Quitter.ico"))?;
        Ok(files)
    }
    fn put(&mut self, extension: &str, bytes: &[u8]) -> std::io::Result<String> {
        use std::io::Write;
        let path = self.dir.join(format!("{}.{extension}", self.files.len()));
        let mut file = std::fs::File::create_new(&path)?;
        self.files.push(path.clone());
        file.write_all(bytes)?;
        let name = path
            .to_string_lossy()
            .replace('\\', "/")
            .replace('%', "%25")
            .replace('#', "%23")
            .replace(' ', "%20");
        Ok(if name.starts_with('/') {
            format!("file://{name}")
        } else {
            format!("file:///{name}")
        })
    }
}
impl Drop for ImageFiles {
    fn drop(&mut self) {
        for path in &self.files {
            let _ = std::fs::remove_file(path);
        }
        let _ = std::fs::remove_dir(&self.dir);
    }
}
type Apps = Vec<(App, bool, u64)>;
struct Session {
    cfg: Config,
    paused: bool,
    demo: bool,
    apps: Apps,
    pending: Option<Receiver<Apps>>,
    images: Option<ImageFiles>,
    icons: HashMap<String, String>,
    error: bool,
    #[cfg(windows)]
    rt: runtime::Runtime,
}
impl Session {
    fn open() -> Self {
        Self::from_config(
            preview(),
            Config::load(profile(), false, 0).expect("Could not read rules"),
        )
    }
    fn from_config(demo: bool, mut cfg: Config) -> Self {
        if demo && !cfg!(test) {
            #[cfg(windows)]
            {
                let base = std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA");
                let path = PathBuf::from(base).join("QuitterLocal/Quitter/regles.json");
                if let Ok(existing) = Config::load(path, false, 0) {
                    cfg.rules = existing.rules;
                    cfg.delay = existing.delay;
                    cfg.threshold = existing.threshold;
                    cfg.auto = existing.auto;
                    cfg.tips = existing.tips;
                    cfg.theme = existing.theme;
                    cfg.en = existing.en;
                }
            }
        }
        Self {
            cfg,
            paused: false,
            demo,
            apps: vec![],
            pending: None,
            images: ImageFiles::new().ok(),
            icons: HashMap::new(),
            error: false,
            #[cfg(windows)]
            rt: Default::default(),
        }
    }
    fn save(&mut self) {
        if !self.demo {
            self.error = self.cfg.save().is_err();
        }
    }
    fn handle(&mut self, q: Value) -> Value {
        let op = q["op"].as_str().unwrap_or("");
        let id = q["id"].as_str().unwrap_or("");
        match op {
            "tick" => {
                #[cfg(windows)]
                let changed = !self.demo && !self.error && self.rt.tick(&mut self.cfg, self.paused);
                #[cfg(windows)]
                let reveal = EVENT.with(|v| {
                    !v.get().is_null()
                        && unsafe { WaitForSingleObject(v.get(), 0) == WAIT_OBJECT_0 }
                });
                #[cfg(not(windows))]
                let (changed, reveal) = (false, false);
                if changed {
                    self.save()
                }
                return json!({"changed":changed,"reveal":reveal,"status":self.cfg.rules.iter().map(|r| (&r.app.id,r.label(self.cfg.en))).collect::<HashMap<_,_>>(),"error":self.error});
            }
            "icon" => {
                if let Some(s) = self.icons.get(id) {
                    return json!(s);
                }
                let app = self
                    .cfg
                    .rules
                    .iter()
                    .map(|r| &r.app)
                    .chain(self.apps.iter().map(|a| &a.0))
                    .find(|a| a.id == id);
                #[cfg(windows)]
                let bytes = app.and_then(icons::png_icon);
                #[cfg(target_os = "macos")]
                let bytes = app.and_then(platform::png_icon);
                let image = bytes
                    .and_then(|v| self.images.as_mut()?.put("png", &v).ok())
                    .unwrap_or_default();
                if self.icons.len() > 1024 {
                    self.icons.clear()
                }
                self.icons.insert(id.into(), image.clone());
                return json!(image);
            }
            "scan" => {
                if self.pending.is_none() {
                    let (tx, rx) = mpsc::channel();
                    self.pending = Some(rx);
                    std::thread::spawn(move || {
                        let _ = tx.send(platform::apps_with_usage());
                    });
                }
                return Value::Null;
            }
            "catalog" => {
                if let Some(rx) = &self.pending {
                    match rx.try_recv() {
                        Ok(a) => self.apps = a,
                        Err(mpsc::TryRecvError::Empty) => return Value::Null,
                        Err(_) => self.apps.clear(),
                    }
                    self.pending = None;
                }
                return json!(
                    self.apps
                        .iter()
                        .filter(|(a, _, _)| !self.cfg.rules.iter().any(|r| r.app.id == a.id))
                        .map(|(a, open, _)| json!({"key":a.id,"label":a.name,"running":open}))
                        .collect::<Vec<_>>()
                );
            }
            "add" => {
                for key in q["ids"].as_array().into_iter().flatten() {
                    if let Some((a, _, _)) = self.apps.iter().find(|(a, _, _)| key == &a.id) {
                        self.cfg.add(a.clone(), true);
                    }
                }
                self.save()
            }
            "files" => {
                let mut count = 0;
                for path in q["paths"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .take(512)
                {
                    if let Some(a) = platform::resolve(path) {
                        if self.cfg.add(a, true) {
                            count += 1
                        }
                    }
                }
                self.save();
                return json!(count);
            }
            "remove" => {
                if let Some(i) = self.cfg.rules.iter().position(|r| r.app.id == id) {
                    self.cfg.remove(i);
                    self.save()
                }
            }
            "rule" => {
                for r in &mut self.cfg.rules {
                    if !q["ids"]
                        .as_array()
                        .is_some_and(|ids| ids.iter().any(|v| v == &r.app.id))
                    {
                        continue;
                    }
                    if let Some(n) = q["delay"].as_u64() {
                        r.delay = n.clamp(1, 10080) as u32;
                    }
                    if let Some(action) = q["action"].as_u64() {
                        r.action = match action {
                            0 => Action::Minimize,
                            2 if engine::can_close(&r.app.id, &r.app.path) => Action::Close,
                            5 if platform::tray_supported(&r.app) => Action::Tray,
                            _ => continue,
                        };
                    }
                    r.timer = Default::default();
                    r.handles.clear();
                    r.state = State::Protected;
                }
                self.save()
            }
            "pause" => {
                self.paused = !self.paused;
                #[cfg(windows)]
                if !self.demo {
                    self.rt.poll(&mut self.cfg, self.paused);
                }
            }
            "widths" => {
                if let Ok(widths) = serde_json::from_value::<[i32; 3]>(q["widths"].clone()) {
                    self.cfg.widths = widths.map(|n| n.clamp(80, 4096));
                    self.save()
                }
                return json!(!self.error);
            }
            "settings" => {
                let start = q["start"].as_bool().unwrap_or_default();
                if !self.demo && start != platform::startup() && !platform::set_startup(start) {
                    return json!(false);
                }
                let c = &mut self.cfg;
                c.tips = q["tips"] == true;
                c.auto = q["auto"] == true;
                c.en = q["en"] == true;
                c.theme = q["theme"].as_u64().unwrap_or(0).min(2) as u32;
                c.threshold = q["threshold"].as_u64().unwrap_or(500).clamp(100, 65536);
                c.delay = q["delay"].as_u64().unwrap_or(10).clamp(1, 10080) as u32;
                self.save();
                return json!(!self.error);
            }
            _ => {}
        }
        let c = &self.cfg;
        json!({"widths":c.widths,"rules":c.rules.iter().map(|r|json!({"key":r.app.id,"label":r.app.name,"delay":r.delay,
            "action":r.action as u32,"closable":engine::can_close(&r.app.id,&r.app.path),
            "tray":platform::tray_supported(&r.app),"web":engine::web(&r.app.id),"status":r.label(c.en)})).collect::<Vec<_>>(),
            "en":c.en,"theme":c.theme,"tips":c.tips,"delay":c.delay,"threshold":c.threshold,"auto":c.auto,
            "paused":self.paused,"preview":self.demo,"error":self.error,"start":platform::startup(),
            "background":std::env::args_os().any(|a|a=="--background"),
            "testArgs":if self.demo{std::env::args().skip(1).collect::<Vec<_>>()}else{vec![]}, "contact":option_env!("QUITTER_CONTACT").unwrap_or(""),"version":env!("CARGO_PKG_VERSION"),"logo":self.images.as_ref().map(|f|f.logo.as_str()).unwrap_or_default()})
    }
}
#[derive(Default)]
pub struct Backend {
    session: RefCell<Option<Session>>,
}
#[qobject(Singleton)]
impl Backend {
    #[qslot]
    fn exchange(&self, query: String) -> String {
        let input = serde_json::from_str(&query).unwrap_or_default();
        self.session
            .borrow_mut()
            .get_or_insert_with(Session::open)
            .handle(input)
            .to_string()
    }
}
#[cfg(windows)]
thread_local! { static EVENT:std::cell::Cell<HANDLE>=const { std::cell::Cell::new(null_mut()) }; }
fn main() {
    #[cfg(windows)]
    if !preview() {
        use windows_sys::Win32::System::LibraryLoader::*;
        unsafe {
            if SetDefaultDllDirectories(
                LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            ) == 0
            {
                return;
            }
        }
    }
    #[cfg(windows)]
    let event = if preview() {
        null_mut()
    } else {
        unsafe {
            let handle = CreateEventW(null(), 0, 0, wide(r"Local\Quitter.Qt.Nicolas.v2").as_ptr());
            if handle.is_null() {
                return;
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                if !std::env::args_os().any(|a| a == "--background") {
                    SetEvent(handle);
                }
                CloseHandle(handle);
                return;
            }
            handle
        }
    };
    #[cfg(windows)]
    EVENT.with(|v| v.set(event));
    if !preview() && Config::load(profile(), false, 0).is_err() {
        #[cfg(windows)]
        unsafe {
            MessageBoxW(
                null_mut(),
                wide("Cannot read the rules file. Quitter stopped without changing it.").as_ptr(),
                wide("Quitter").as_ptr(),
                MB_OK | MB_ICONWARNING,
            );
        }
        return;
    }
    QApp::new()
        .application_name("Quitter")
        .register::<Backend>()
        .load_qml(include_bytes!("Main.qml"))
        .run();
}

#[cfg(all(test, windows))]
#[test]
fn preview_edits_only_selected_rules_in_memory() {
    let path = std::env::temp_dir().join(format!("quitter-edit-{}-test.json", std::process::id()));
    assert!(!path.exists());
    let mut cfg = Config::load(path.clone(), false, 0).unwrap();
    for name in [r"C:\SampleA.exe", r"C:\SampleB.exe", r"C:\SampleC.exe"] {
        assert!(cfg.add(App::exe(name), true));
    }
    let mut session = Session::from_config(true, cfg);
    let ids: Vec<_> = session
        .cfg
        .rules
        .iter()
        .take(2)
        .map(|r| r.app.id.clone())
        .collect();
    let old = session.cfg.rules[2].delay;
    session.handle(json!({"op":"rule","ids":ids,"delay":42}));
    assert_eq!(session.cfg.rules[0].delay, 42);
    assert_eq!(session.cfg.rules[1].delay, 42);
    assert_eq!(session.cfg.rules[2].delay, old);
    assert_eq!(session.handle(json!({"op":"tick"}))["changed"], false);
    assert!(!path.exists());
}
