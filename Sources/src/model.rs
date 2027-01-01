// Quitter - compatibilité des règles, conservation des préférences et écriture atomique
// Date : 01/01/2027
mod columns;
use crate::engine::*;
#[cfg(windows)]
use crate::wide;
use serde_json::{Value as V, json};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
#[cfg(windows)]
use windows_sys::Win32::Storage::FileSystem::*;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub path: String,
    pub link: String,
    pub icon: String,
}
pub fn text(v: &V, k: &str) -> String {
    v[k].as_str().unwrap_or("").into()
}
impl App {
    pub fn from(v: &V) -> Self {
        Self {
            id: text(v, "id"),
            name: text(v, "name"),
            path: text(v, "path"),
            link: text(v, "link"),
            icon: text(v, "icon"),
        }
    }
    pub fn exe(p: &str) -> Self {
        let path = p.replace('\\', "/");
        let id = identity(&path);
        let name = match id.as_str() {
            "steam" => "Steam",
            "epic" => "Epic Games",
            "iobit" => "IObit Uninstaller",
            _ => match path
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .to_lowercase()
                .as_str()
            {
                "explorer.exe" => "File Explorer",
                "chrome.exe" => "Google Chrome",
                "logioptionsplus.exe" => "Logi Options+",
                "windowsterminal.exe" => "Windows Terminal",
                _ => Path::new(&path)
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or("App"),
            },
        }
        .to_owned();
        Self {
            id,
            path,
            name,
            icon: String::new(),
            link: String::new(),
        }
    }
}
#[derive(Clone)]
pub struct Rule {
    pub app: App,
    pub delay: u32,
    pub action: Action,
    pub timer: Timer,
    pub handles: BTreeSet<(usize, u32)>,
    pub state: State,
    pub left: u64,
    raw: V,
}
impl Rule {
    pub fn new(app: App, delay: u32) -> Self {
        Self {
            app,
            delay,
            action: Action::Minimize,
            timer: Timer::default(),
            handles: BTreeSet::new(),
            state: State::Missing,
            left: 0,
            raw: json!({}),
        }
    }
    pub fn label(&self, en: bool) -> String {
        use State::*;
        let pair = match self.state {
            Paused => ("En pause", "Paused"),
            Missing => ("Sans fenêtre", "No window"),
            Minimized => ("Réduite", "Minimized"),
            Active => ("Active", "Active"),
            Protected => ("Protégée", "Protected"),
            Pending => ("Non confirmée", "Unconfirmed"),
            Unavailable => ("Indisponible", "Unavailable"),
            Waiting => return format!("{} min {:02} s", self.left / 60, self.left % 60),
            Ready | Sent => ("En cours…", "Pending"),
            Denied => ("Accès refusé", "Access denied"),
        };
        if en { pair.1 } else { pair.0 }.to_string()
    }
}
pub struct Config {
    pub rules: Vec<Rule>,
    pub delay: u32,
    pub threshold: u64,
    pub auto: bool,
    pub tips: bool,
    pub en: bool,
    pub theme: u32,
    pub name_width: i32,
    pub widths: [i32; 3],
    pub order: [i32; 5],
    pub removed: V,
    pub exclude: BTreeSet<String>,
    raw: V,
    path: PathBuf,
    original: Option<Vec<u8>>,
}
impl Config {
    pub fn load(path: PathBuf, en: bool, theme: u32) -> io::Result<Self> {
        let original = match fs::read(&path) {
            Ok(b) => Some(b),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        let raw: V = if let Some(b) = &original {
            serde_json::from_slice(b)?
        } else {
            json!({"regles":[]})
        };
        let error = || io::Error::other("Invalid Quitter rules");
        let mut rules = Vec::new();
        let mut exclude = BTreeSet::new();
        if let Some(arr) = raw["exclusions"].as_array() {
            for e in arr {
                exclude.insert(e.as_str().ok_or_else(error)?.to_owned());
            }
        }
        for v in raw["regles"].as_array().ok_or_else(error)? {
            let a = App::from(v);
            if a.id.is_empty() || rules.iter().any(|r: &Rule| r.app.id == a.id) {
                return Err(error());
            }
            if v["action"] == 3 {
                exclude.insert(a.id);
                continue;
            }
            let mut rule = Rule::new(a, v["minutes"].as_u64().unwrap_or(6).clamp(1, 10080) as u32);
            rule.action = match v["action"].as_i64().unwrap_or(0) {
                2 if can_close(&rule.app.id, &rule.app.path) => Action::Close,
                5 => Action::Tray,
                0..=2 => Action::Minimize,
                _ => return Err(error()),
            };
            rule.raw = v.clone();
            rules.push(rule);
        }
        let ([name_width, delay_width, action_width, state_width], order) =
            columns::restore(&path, &raw);
        let widths = [delay_width, action_width, state_width];
        Ok(Self {
            rules,
            delay: raw["delai"].as_u64().unwrap_or(10).clamp(1, 10080) as u32,
            threshold: raw["seuil"].as_u64().unwrap_or(500).clamp(100, 65536),
            tips: raw["tooltips"].as_bool().unwrap_or(false),
            auto: raw["auto"].as_bool().unwrap_or(true),
            en: raw["english"].as_bool().unwrap_or(en),
            theme: raw["theme"].as_u64().unwrap_or(theme as u64).min(2) as u32,
            name_width,
            widths,
            order,
            removed: if raw["removed"].is_object() {
                raw["removed"].clone()
            } else {
                json!({})
            },
            exclude,
            raw,
            path,
            original,
        })
    }
    pub fn save(&mut self) -> io::Result<()> {
        let mut data = self.raw.clone();
        data["tooltips"] = self.tips.into();
        data["auto"] = self.auto.into();
        data["seuil"] = self.threshold.into();
        data["delai"] = self.delay.into();
        data["theme"] = self.theme.into();
        data["english"] = self.en.into();
        data["columnNameWidth"] = json!(self.name_width);
        data["columnWidths"] = json!(self.widths);
        data["columnOrder"] = json!(self.order);
        data["exclusions"] = json!(self.exclude);
        data["removed"] = self.removed.clone();
        data["regles"] = V::Array(
            self.rules
                .iter()
                .map(|r| {
                    let mut o = r.raw.clone();
                    let a = &r.app;
                    for (k, s) in [
                        ("id", &a.id),
                        ("name", &a.name),
                        ("path", &a.path),
                        ("icon", &a.icon),
                        ("link", &a.link),
                    ] {
                        o[k] = json!(s)
                    }
                    o["minutes"] = r.delay.into();
                    o["action"] = (r.action as u32).into();
                    o
                })
                .collect(),
        );
        let bytes = serde_json::to_vec_pretty(&data)?;
        if self.original.as_ref() == Some(&bytes) {
            return Ok(());
        }
        let dir = self.path.parent().unwrap();
        fs::create_dir_all(dir)?;
        let tmp = dir.join(format!("rules-{}.tmp", std::process::id()));
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        let res = (|| {
            f.write_all(&bytes)?;
            f.sync_all()?;
            drop(f);
            if let Some(before) = &self.original {
                if &fs::read(&self.path)? != before {
                    return Err(io::Error::other("Changed externally"));
                }
            }
            #[cfg(windows)]
            let flags = if self.original.is_some() {
                MOVEFILE_REPLACE_EXISTING
            } else {
                0
            };
            #[cfg(windows)]
            if unsafe {
                MoveFileExW(
                    wide(&tmp.to_string_lossy()).as_ptr(),
                    wide(&self.path.to_string_lossy()).as_ptr(),
                    flags | MOVEFILE_WRITE_THROUGH,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            #[cfg(not(windows))]
            if self.original.is_some() {
                fs::rename(&tmp, &self.path)?;
            } else {
                fs::hard_link(&tmp, &self.path)?;
                fs::remove_file(&tmp)?;
            }
            self.original = Some(bytes);
            Ok(())
        })();
        if res.is_err() {
            let _ = fs::remove_file(tmp);
        }
        res
    }
    pub fn add(&mut self, a: App, manual: bool) -> bool {
        if a.id.is_empty()
            || a.path.to_lowercase().ends_with("/quitter.exe")
            || a.path.to_lowercase().ends_with("/quitterquick.exe")
            || (!manual && self.exclude.contains(&a.id))
        {
            return false;
        }
        if let Some(r) = self.rules.iter_mut().find(|r| r.app.id == a.id) {
            if manual && !a.link.is_empty() {
                r.app = a;
                return true;
            }
            return false;
        }
        self.exclude.remove(&a.id);
        let old = self
            .removed
            .as_object_mut()
            .unwrap()
            .remove(&a.id)
            .unwrap_or_default();
        let mut r = Rule::new(
            a,
            old["minutes"]
                .as_u64()
                .unwrap_or(self.delay as u64)
                .clamp(1, 10080) as u32,
        );
        if manual && old["action"] == 5 && crate::platform::tray_supported(&r.app) {
            r.action = Action::Tray
        }
        self.rules.push(r);
        true
    }
    pub fn remove(&mut self, index: usize) {
        let r = self.rules.remove(index);
        self.exclude.insert(r.app.id.clone());
        self.removed[&r.app.id] = json!({"minutes":r.delay,"action":r.action as u32});
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration() {
        let p = std::env::temp_dir().join(format!("quit-{}-migration.json", std::process::id()));
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&p)
            .unwrap();
        f.write_all(br#"{"regles":[{"id":"c:/x.exe","name":"X","path":"c:/x.exe","minutes":32,"action":2,"extra":42}],"other":"unknown"}"#).unwrap();
        drop(f);
        let mut c = Config::load(p.clone(), true, 0).unwrap();
        assert!(!c.tips);
        c.tips = true;
        c.save().unwrap();
        assert!(Config::load(p.clone(), true, 0).unwrap().tips);
        let j: V = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
        assert_eq!(j["regles"][0]["extra"], 42);
        assert_eq!(j["other"], "unknown");
        let app = c.rules[0].app.clone();
        c.remove(0);
        assert!(!c.add(app.clone(), false));
        assert!(c.add(app, true));
        assert_eq!(c.rules[0].delay, 32);
        assert_eq!(c.rules[0].action, Action::Minimize);
        fs::write(&p, "invalid").unwrap();
        assert!(c.save().is_err());
        assert!(Config::load(p.clone(), false, 0).is_err());
        assert_eq!(fs::read_to_string(&p).unwrap(), "invalid");
        fs::remove_file(p).unwrap();
    }
}
