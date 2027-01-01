// Quitter - minuteurs par application et garde-fous de fermeture
// Date : 01/01/2027
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Action {
    Minimize = 0,
    Close = 2,
    Tray = 5,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum State {
    Paused,
    Missing,
    Minimized,
    Active,
    Protected,
    Pending,
    Unavailable,
    Waiting,
    Ready,
    Sent,
    Denied,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Sample {
    pub now: u64,
    pub total: usize,
    pub visible: usize,
    pub changed: bool,
    pub paused: bool,
    pub gap: bool,
    pub unknown_foreground: bool,
    pub active: bool,
    pub protected: bool,
    pub close_allowed: bool,
    pub tray_supported: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Timer {
    pub since: u64,
    pub sent: bool,
}

impl Timer {
    pub fn reset(&mut self, now: u64) {
        self.since = now;
        self.sent = false;
    }
    pub fn remaining(&self, now: u64, minutes: u32) -> u64 {
        let delay = u64::from(minutes.clamp(1, 10080)) * 60_000;
        delay
            .saturating_sub(now.saturating_sub(self.since))
            .div_ceil(1000)
    }
    pub fn sample(&mut self, s: Sample, action: Action, minutes: u32) -> State {
        use State::*;
        if s.changed || s.now < self.since {
            self.reset(s.now);
        }
        let hold = if s.paused {
            Some(Paused)
        } else if s.total == 0 {
            Some(Missing)
        } else if s.visible == 0 {
            Some(Minimized)
        } else if s.active {
            Some(Active)
        } else if s.gap || s.unknown_foreground || s.protected || s.visible > s.total {
            Some(Protected)
        } else {
            None
        };
        if let Some(state) = hold {
            self.reset(s.now);
            return state;
        }
        if self.sent {
            return Pending;
        }
        if self.remaining(s.now, minutes) > 0 {
            return Waiting;
        }
        // Ne pas fermer toutes les fenêtres d’un processus ni rejouer une demande d’enregistrement.
        if action == Action::Close && (!s.close_allowed || s.total != 1 || s.visible != 1) {
            self.reset(s.now);
            return Protected;
        }
        if action == Action::Tray && !s.tray_supported {
            self.reset(s.now);
            return Unavailable;
        }
        Ready
    }
    pub fn complete(&mut self, now: u64, sent: bool) -> State {
        if sent {
            self.sent = true;
            State::Sent
        } else {
            self.reset(now);
            State::Denied
        }
    }
}

pub fn identity(path: &str) -> String {
    let p = path.replace('\\', "/").to_lowercase();
    let exe = p.rsplit('/').next().unwrap_or_default();
    match exe {
        "steam.exe" | "steamwebhelper.exe" => "steam".into(),
        "epicgameslauncher.exe" | "epicwebhelper.exe" => "epic".into(),
        "iobituninstallerportable.exe" | "iobituninstaler.exe" | "iobituninstaller.exe" => {
            "iobit".into()
        }
        _ => {
            if let Some((_, tail)) = p.split_once("/windowsapps/") {
                format!(
                    "package:{}:{exe}",
                    tail.split('_').next().unwrap_or_default()
                )
            } else {
                p
            }
        }
    }
}
pub fn web(id: &str) -> bool {
    id.strip_prefix("web:")
        .is_some_and(|v| v.len() == 32 && v.bytes().all(|c| (b'a'..=b'p').contains(&c)))
}
pub fn can_close(id: &str, path: &str) -> bool {
    if id.starts_with("web:") {
        return web(id);
    }
    let key = identity(path);
    !id.is_empty()
        && !key.is_empty()
        && !matches!(id, "steam" | "epic")
        && !matches!(key.as_str(), "steam" | "epic")
        && !matches!(
            key.rsplit('/').next().unwrap_or_default(),
            "chrome.exe" | "chrome_proxy.exe" | "quitter.exe" | "quitterquick.exe"
        )
}
pub fn chrome_matches(native: &str, id: &str, catalog: &[&str]) -> bool {
    if !web(id) {
        return false;
    }
    let Some(actual) = native.strip_prefix("Chrome._crx_") else {
        return false;
    };
    if actual == &id[4..] {
        return true;
    }
    let short = |v: &str| format!("{}{}", &v[4..14], &v[20..]);
    if actual != short(id) {
        return false;
    }
    let mut found = false;
    for &entry in catalog {
        if web(entry) && short(entry) == actual {
            if entry != id {
                return false;
            }
            found = true;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(now: u64) -> Sample {
        Sample {
            now,
            total: 1,
            visible: 1,
            close_allowed: true,
            ..Default::default()
        }
    }
    #[test]
    fn deadline() {
        let mut t = Timer::default();
        assert_eq!(t.sample(at(59999), Action::Minimize, 1), State::Waiting);
        assert_eq!(t.remaining(59999, 1), 1);
        assert_eq!(t.sample(at(60000), Action::Minimize, 1), State::Ready);
    }
    #[test]
    fn activity_restarts_timer() {
        for s in [
            Sample {
                active: true,
                ..at(59999)
            },
            Sample {
                paused: true,
                ..at(59999)
            },
            Sample {
                gap: true,
                ..at(59999)
            },
            Sample {
                protected: true,
                ..at(59999)
            },
            Sample {
                changed: true,
                ..at(59999)
            },
            Sample {
                unknown_foreground: true,
                ..at(59999)
            },
        ] {
            let mut t = Timer::default();
            assert_ne!(t.sample(s, Action::Close, 1), State::Ready);
            assert_eq!(t.sample(at(60000), Action::Close, 1), State::Waiting);
        }
    }
    #[test]
    fn single_close_only() {
        let mut t = Timer::default();
        assert_eq!(
            t.sample(
                Sample {
                    total: 2,
                    ..at(60000)
                },
                Action::Close,
                1
            ),
            State::Protected
        );
        assert_eq!(t.sample(at(60001), Action::Close, 1), State::Waiting);
        assert_eq!(t.sample(at(120000), Action::Close, 1), State::Ready);
        t.complete(120000, true);
        assert_eq!(t.sample(at(180000), Action::Close, 1), State::Pending);
    }
    #[test]
    fn tray_requires_support() {
        assert_eq!(
            Timer::default().sample(at(60000), Action::Tray, 1),
            State::Unavailable
        );
    }
    #[test]
    fn never_close_browser_or_launcher() {
        for p in [
            "C:/app/chrome.exe",
            "C:/app/chrome_proxy.exe",
            "D:/Steam/Steam.exe",
            "D:/EpicWebHelper.exe",
        ] {
            assert!(!can_close(&identity(p), p));
        }
    }
    #[test]
    fn truncated_chrome_ids() {
        let a = "web:aaaaaaaaaabbbbbbcccccccccccccccc";
        let b = "web:aaaaaaaaaaddddddcccccccccccccccc";
        let native = "Chrome._crx_aaaaaaaaaacccccccccccccccc";
        assert!(!chrome_matches(native, a, &[]));
        assert!(chrome_matches(native, a, &[a]));
        assert!(!chrome_matches(native, a, &[a, b]));
        assert!(chrome_matches(
            &format!("Chrome._crx_{}", &a[4..]),
            a,
            &[a, b]
        ));
    }
    #[test]
    fn stable_store_identity() {
        assert_eq!(
            identity("C:/Program Files/WindowsApps/Foo_1_x64/App.exe"),
            identity("C:/Program Files/WindowsApps/Foo_2_x64/App.exe")
        );
    }
}
