// Quitter - asynchronous Windows inventory and guarded window operations
// Date : 01/01/2027
use crate::{
    engine::*,
    model::{App, Config, Rule},
    platform::{self, Apartment, Catalog, decode},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    mem::size_of,
    sync::{
        Arc,
        mpsc::{self, Receiver, TryRecvError},
    },
    time::Instant,
};
use windows::Win32::{
    Storage::EnhancedStorage::PKEY_AppUserModel_ID,
    System::Com::StructuredStorage::{PropVariantClear, PropVariantToString},
    UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{
        Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
        Gdi::*,
    },
    System::{ProcessStatus::*, Threading::*},
    UI::{Input::KeyboardAndMouse::IsWindowEnabled, WindowsAndMessaging::*},
};

#[derive(Clone, Debug)]
struct Window {
    handle: usize,
    pid: u32,
    app: App,
    minimized: bool,
    protected: bool,
}
struct Process(HANDLE);
impl Drop for Process {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
impl Process {
    fn open(pid: u32) -> Option<Self> {
        if pid == 0 {
            return None;
        }
        let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if h.is_null() { None } else { Some(Self(h)) }
    }
    fn path(&self) -> Option<String> {
        let mut buf = vec![0u16; 4096];
        let mut len = buf.len() as u32;
        if unsafe { QueryFullProcessImageNameW(self.0, 0, buf.as_mut_ptr(), &mut len) } == 0 {
            return None;
        }
        String::from_utf16(&buf[..len as usize])
            .ok()
            .map(|p| p.replace('\\', "/"))
    }
    fn bytes(&self) -> Option<u64> {
        let mut pm: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
        pm.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        (unsafe { K32GetProcessMemoryInfo(self.0, &mut pm, pm.cb) } != 0)
            .then_some(pm.WorkingSetSize as u64)
    }
}
type Usage = BTreeMap<String, u64>;
pub(crate) fn memory() -> Usage {
    let mut usage = Usage::new();
    let mut ids = vec![0u32; 1024];
    loop {
        let mut bytes = 0;
        if unsafe { K32EnumProcesses(ids.as_mut_ptr(), (ids.len() * 4) as u32, &mut bytes) } == 0 {
            return usage;
        }
        let len = bytes as usize / 4;
        if len < ids.len() {
            ids.truncate(len);
            break;
        }
        if ids.len() >= 1024 * 1024 {
            return usage;
        }
        ids.resize(ids.len() * 2, 0)
    }
    for pid in ids {
        let Some(process) = Process::open(pid) else {
            continue;
        };
        if let (Some(path), Some(bytes)) = (process.path(), process.bytes()) {
            let entry = usage.entry(identity(&path)).or_default();
            *entry = entry.saturating_add(bytes);
        }
    }
    usage
}
fn automatic(app: &App) -> bool {
    if app.path.is_empty() || app.id.starts_with("web:") {
        return false;
    }
    let lower = app.path.replace('\\', "/").to_lowercase();
    let exe = lower.rsplit('/').next().unwrap_or("");
    if exe == "explorer.exe" || matches!(&app.id[..], "steam" | "epic" | "iobit") {
        return true;
    }
    if lower.split('/').any(|p| {
        matches!(
            p,
            "windows" | "jeux" | "steamapps" | "games" | "xboxgames" | "epic games"
        )
    }) {
        return false;
    }
    !(exe.starts_with("autohotkey")
        || exe.starts_with("powertoys")
        || matches!(
            exe,
            "quitter.exe"
                | "quitterquick.exe"
                | "taskmgr.exe"
                | "flow.launcher.exe"
                | "mstsc.exe"
                | "obs64.exe"
                | "vlc.exe"
                | "mpv.exe"
                | "vmware.exe"
                | "msedgewebview2.exe"
                | "applicationframehost.exe"
                | "shellexperiencehost.exe"
                | "textinputhost.exe"
                | "searchhost.exe"
                | "startmenuexperiencehost.exe"
                | "lockapp.exe"
                | "consent.exe"
        ))
}
fn native_id(h: HWND) -> Option<String> {
    unsafe {
        let store: IPropertyStore =
            SHGetPropertyStoreForWindow(windows::Win32::Foundation::HWND(h)).ok()?;
        let mut prop = store.GetValue(&PKEY_AppUserModel_ID).ok()?;
        let mut data = [0u16; 512];
        let result = PropVariantToString(&prop, &mut data);
        let _ = PropVariantClear(&mut prop);
        result.ok().map(|_| decode(&data))
    }
}
fn identify(h: HWND, pid: u32, catalog: &Catalog) -> Option<App> {
    let path = Process::open(pid)?.path()?;
    let mut app = App::exe(&path);
    if app.id.ends_with("/chrome.exe") {
        let native = native_id(h)?;
        if native.contains("_crx_") {
            let all: Vec<_> = catalog
                .keys()
                .filter(|k| web(k))
                .map(String::as_str)
                .collect();
            let mut id = format!("web:{}", native.strip_prefix("Chrome._crx_")?);
            if !web(&id) {
                id = all
                    .iter()
                    .find(|k| chrome_matches(&native, k, &all))?
                    .to_string()
            }
            if let Some(known) = catalog.get(&id) {
                return Some(known.clone());
            }
            app.id = id;
            app.name = "Chrome app".into();
        }
    }
    Some(app)
}
fn pid_for(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(h, &mut pid);
    };
    pid
}
#[cfg(test)]
mod desktop_tests;
unsafe fn active_owner() -> HWND {
    #[cfg(test)]
    if let Some(id) = std::num::NonZeroU32::new(desktop_tests::QUEUE.get()) {
        return unsafe { GetAncestor(desktop_tests::queue_window(id.get()), GA_ROOTOWNER) };
    }
    unsafe { GetAncestor(GetForegroundWindow(), GA_ROOTOWNER) }
}
fn foreground(catalog: &Catalog) -> Option<String> {
    let h = unsafe { active_owner() };
    if h.is_null() {
        return None;
    }
    identify(h, pid_for(h), catalog).map(|a| a.id)
}
fn fullscreen(h: HWND) -> bool {
    unsafe {
        let mut rect = RECT::default();
        let mut info = MONITORINFO::default();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetWindowRect(h, &mut rect) == 0
            || GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info) == 0
        {
            return true;
        }
        let bounds = info.rcMonitor;
        rect.left <= bounds.left
            && rect.top <= bounds.top
            && rect.right >= bounds.right
            && rect.bottom >= bounds.bottom
    }
}
unsafe fn visible(h: HWND) -> bool {
    // An inactive desktop is itself hidden. Check the real top-level style
    // only for our isolated fixture. Production always checks the full ancestry.
    #[cfg(test)]
    if desktop_tests::QUEUE.get() != 0 {
        return unsafe { GetWindowLongPtrW(h, GWL_STYLE) } as u32 & WS_VISIBLE != 0;
    }
    unsafe { IsWindowVisible(h) != 0 }
}
fn inspect(h: HWND, catalog: &Catalog) -> Option<Window> {
    unsafe {
        if !visible(h)
            || GetWindowTextLengthW(h) == 0
            || !GetWindow(h, GW_OWNER).is_null()
            || GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_MINIMIZEBOX == 0
            || GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0
        {
            return None;
        }
        let pid = pid_for(h);
        if pid == 0 || pid == GetCurrentProcessId() {
            return None;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(
            h,
            DWMWA_CLOAKED as u32,
            (&mut cloaked as *mut u32).cast(),
            4,
        ) < 0
            || cloaked != 0
        {
            return None;
        }
        let mut class = [0u16; 256];
        if GetClassNameW(h, class.as_mut_ptr(), 256) == 0 {
            return None;
        }
        let class = decode(&class);
        if matches!(
            &class[..],
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return None;
        }
        let app = identify(h, pid, catalog)?;
        if app.id.ends_with("/explorer.exe") && class != "CabinetWClass" {
            return None;
        }
        let minimized = IsIconic(h) != 0;
        Some(Window {
            handle: h as usize,
            pid,
            app,
            minimized,
            protected: IsWindowEnabled(h) == 0 || (!minimized && fullscreen(h)),
        })
    }
}
fn windows(catalog: &Catalog) -> Option<Vec<Window>> {
    unsafe extern "system" fn collect(h: HWND, data: LPARAM) -> i32 {
        let list = unsafe { &mut *(data as *mut Vec<usize>) };
        list.push(h as usize);
        1
    }
    let mut handles = Vec::<usize>::new();
    if unsafe { EnumWindows(Some(collect), (&mut handles as *mut Vec<usize>) as isize) } == 0 {
        return None;
    }
    Some(
        handles
            .into_iter()
            .filter_map(|h| inspect(h as HWND, catalog))
            .collect(),
    )
}
pub(crate) fn open_apps(catalog: &Catalog) -> Vec<App> {
    let _com = Apartment::enter();
    let mut seen = BTreeSet::new();
    windows(catalog)
        .unwrap_or_default()
        .into_iter()
        .filter(|w| seen.insert(w.app.id.clone()))
        .map(|w| platform::present(&w.app, catalog))
        .collect()
}
fn change(w: &Window, action: Action, catalog: &Catalog) -> bool {
    let h = w.handle as HWND;
    if w.protected || w.minimized || w.pid == 0 {
        return false;
    }
    if action == Action::Tray && !platform::tray_supported(&w.app) {
        return false;
    }
    if action == Action::Close && !can_close(&w.app.id, &w.app.path) {
        return false;
    }
    let Some(current) = inspect(h, catalog) else {
        return false;
    };
    if current.pid != w.pid || current.app.id != w.app.id || current.protected || current.minimized
    {
        return false;
    }
    if action == Action::Close && web(&w.app.id) {
        let Some(native) = native_id(h) else {
            return false;
        };
        let keys: Vec<_> = catalog.keys().map(String::as_str).collect();
        if !chrome_matches(&native, &w.app.id, &keys) {
            return false;
        }
    }
    if foreground(catalog).is_none_or(|id| id == w.app.id) {
        return false;
    }
    unsafe {
        let active = active_owner();
        if active.is_null()
            || active == h
            || !visible(h)
            || IsIconic(h) != 0
            || IsWindowEnabled(h) == 0
            || !GetWindow(h, GW_OWNER).is_null()
            || fullscreen(h)
            || pid_for(h) != w.pid
        {
            return false;
        }
        match action {
            Action::Close => PostMessageW(h, WM_CLOSE, 0, 0) != 0,
            Action::Minimize | Action::Tray => ShowWindowAsync(h, SW_SHOWMINNOACTIVE) != 0,
        }
    }
}

struct Snapshot {
    at: Instant,
    windows: Vec<Window>,
    active: Option<String>,
    usage: Option<Usage>,
    catalog: Arc<Catalog>,
}
struct Review {
    catalog: Arc<Catalog>,
    changes: Vec<(App, Option<App>)>,
}
fn job<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<Receiver<T>> {
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("Quitter inventory".into())
        .spawn(move || {
            let _ = tx.send(work());
        })
        .ok()?;
    Some(rx)
}
fn take<T>(slot: &mut Option<Receiver<T>>) -> Option<T> {
    let result = slot.as_ref()?.try_recv();
    if matches!(result, Err(TryRecvError::Empty)) {
        return None;
    }
    *slot = None;
    result.ok()
}
fn review(rules: Vec<App>) -> Review {
    let catalog = Arc::new(platform::catalog());
    let mut changes = Vec::new();
    for a in rules {
        if !catalog.contains_key(&a.id) && platform::uninstalled(&a) {
            changes.push((a, None));
        } else {
            let mut item = platform::present(&a, &catalog);
            if a.id.starts_with("package:") {
                if let Some(new) = catalog.get(&a.id) {
                    item.path = new.path.clone()
                }
            }
            if a != item {
                changes.push((a, Some(item)))
            }
        }
    }
    Review { catalog, changes }
}
fn apply_review(config: &mut Config, changes: Vec<(App, Option<App>)>) -> bool {
    let mut changed = false;
    for (original, new) in changes {
        let Some(i) = config.rules.iter().position(|r| r.app == original) else {
            continue;
        };
        if let Some(item) = new {
            config.rules[i].app = item;
            changed = true
        } else if config.rules[i].handles.is_empty() && config.rules[i].state == State::Missing {
            let r = config.rules.remove(i);
            let a = r.app;
            config.removed[&a.id] = serde_json::json!({"id":a.id,"name":a.name,"path":a.path,"icon":a.icon,"link":a.link,"minutes":r.delay,"action":r.action as u32});
            changed = true
        }
    }
    changed
}
fn process_rule(
    rule: &mut Rule,
    list: &[Window],
    active: Option<&str>,
    now: u64,
    gap: bool,
    support: impl FnOnce(&App) -> bool,
    mut send: impl FnMut(&Window, Action) -> bool,
) -> bool {
    let matches: Vec<_> = list.iter().filter(|w| w.app.id == rule.app.id).collect();
    let mut changed = false;
    let handles = matches
        .iter()
        .map(|w| (w.handle, w.pid))
        .collect::<BTreeSet<_>>();
    let mut visible = matches
        .iter()
        .copied()
        .filter(|w| !w.minimized)
        .collect::<Vec<_>>();
    if rule.app.id.starts_with("package:")
        && matches.len() == 1
        && matches[0].app.path != rule.app.path
    {
        rule.app.path = matches[0].app.path.clone();
        changed = true
    }
    let sample = Sample {
        now,
        total: handles.len(),
        visible: visible.len(),
        changed: handles != rule.handles,
        paused: false,
        gap,
        unknown_foreground: active.is_none_or(str::is_empty),
        active: active == Some(&rule.app.id),
        protected: visible.iter().any(|w| w.protected),
        close_allowed: can_close(&rule.app.id, &rule.app.path),
        tray_supported: rule.action != Action::Tray
            || rule.timer.remaining(now, rule.delay) > 0
            || support(&rule.app),
    };
    rule.handles = handles;
    rule.state = rule.timer.sample(sample, rule.action, rule.delay);
    if rule.state == State::Ready {
        let mut sent = false;
        for w in visible.drain(..) {
            sent |= send(w, rule.action)
        }
        rule.state = rule.timer.complete(now, sent);
    }
    rule.left = rule.timer.remaining(now, rule.delay);
    changed
}
#[derive(Default)]
pub struct Runtime {
    pub just_sampled: bool,
    start: Option<Instant>,
    last: Option<Instant>,
    measured: Option<Instant>,
    reviewed: Option<Instant>,
    catalog: Arc<Catalog>,
    scan: Option<Receiver<Option<Snapshot>>>,
    review: Option<Receiver<Review>>,
    paused: bool,
}
impl Runtime {
    fn reset(&mut self, c: &mut Config, paused: bool) {
        self.scan = None;
        self.last = None;
        self.paused = paused;
        for r in &mut c.rules {
            r.timer.reset(0);
            r.handles.clear();
            r.state = if paused {
                State::Paused
            } else {
                State::Protected
            };
            r.left = u64::from(r.delay) * 60;
        }
    }
    pub fn tick(&mut self, c: &mut Config, paused: bool) -> bool {
        let changed = self.poll(c, paused);
        if paused {
            return changed;
        }
        let at = Instant::now();
        self.start.get_or_insert(at);
        if self.review.is_none() && self.reviewed.is_none_or(|t| t.elapsed().as_secs() >= 900) {
            let apps = c.rules.iter().map(|r| r.app.clone()).collect();
            self.review = job(move || review(apps));
            self.reviewed = Some(at)
        }
        if self.scan.is_none() && (c.auto || !c.rules.is_empty()) {
            let measure = c.auto && self.measured.is_none_or(|t| t.elapsed().as_secs() >= 60);
            let catalog = self.catalog.clone();
            self.scan = job(move || {
                let _com = Apartment::enter();
                let usage = measure.then(memory);
                let windows = windows(&catalog)?;
                let active = foreground(&catalog);
                Some(Snapshot {
                    at,
                    windows,
                    active,
                    usage,
                    catalog,
                })
            });
        }
        changed
    }
    pub fn poll(&mut self, c: &mut Config, paused: bool) -> bool {
        self.just_sampled = false;
        if paused != self.paused {
            self.reset(c, paused)
        }
        if paused {
            return false;
        }
        let mut changed = false;
        if let Some(result) = take(&mut self.review) {
            self.catalog = result.catalog;
            changed = apply_review(c, result.changes)
        }
        let Some(result) = take(&mut self.scan) else {
            return changed;
        };
        let Some(snapshot) = result.filter(|s| s.at.elapsed().as_secs() < 5) else {
            self.reset(c, false);
            return changed;
        };
        self.just_sampled = true;
        let Snapshot {
            at,
            windows: list,
            active,
            usage,
            catalog,
        } = snapshot;
        let _com = Apartment::enter();
        let now = at
            .saturating_duration_since(self.start.unwrap_or(at))
            .as_millis() as u64;
        let gap = self
            .last
            .is_none_or(|t| at.saturating_duration_since(t).as_millis() > 15000);
        self.last = Some(at);
        if let Some(usage) = usage.filter(|_| c.auto) {
            self.measured = Some(at);
            for w in &list {
                if !w.protected
                    && automatic(&w.app)
                    && usage.get(&w.app.id).copied().unwrap_or_default()
                        >= c.threshold.saturating_mul(1048576)
                {
                    let app = catalog
                        .get(&w.app.id)
                        .cloned()
                        .unwrap_or_else(|| w.app.clone());
                    changed |= c.add(app, false);
                }
            }
        }
        let fresh = foreground(&catalog);
        let active = if fresh == active {
            active.as_deref()
        } else {
            None
        };
        for rule in &mut c.rules {
            changed |= process_rule(
                rule,
                &list,
                active,
                now,
                gap,
                platform::tray_supported,
                |w, action| {
                    if at.elapsed().as_secs() >= 5 {
                        return false;
                    }
                    if action == Action::Close {
                        let Some(check) = windows(&catalog) else {
                            return false;
                        };
                        let mut candidates = check
                            .iter()
                            .filter(|candidate| candidate.app.id == w.app.id);
                        if !candidates
                            .next()
                            .is_some_and(|x| x.handle == w.handle && x.pid == w.pid)
                            || candidates.next().is_some()
                        {
                            return false;
                        }
                    }
                    change(w, action, &catalog)
                },
            );
        }
        changed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fake(handle: usize) -> Window {
        Window {
            app: App::exe("C:/Test/Sample.exe"),
            handle,
            pid: 101,
            minimized: false,
            protected: false,
        }
    }
    #[test]
    fn stable_identity_and_deadline() {
        let w = fake(1);
        let mut r = Rule::new(w.app.clone(), 1);
        r.action = Action::Close;
        let mut events = Vec::new();
        let mut run = |now, windows: &[Window], active| {
            process_rule(
                &mut r,
                windows,
                active,
                now,
                false,
                |_| true,
                |w, a| {
                    events.push((w.handle, a));
                    true
                },
            );
            r.state
        };
        assert_eq!(run(0, &[w.clone()], Some("other")), State::Waiting);
        assert_eq!(
            run(60000, &[w.clone(), fake(2)], Some("other")),
            State::Waiting
        );
        assert_eq!(
            run(120000, &[w.clone(), fake(2)], Some("other")),
            State::Protected
        );
        assert_eq!(run(121000, &[w.clone()], Some("other")), State::Waiting);
        assert_eq!(run(181000, &[w.clone()], None), State::Protected);
        assert_eq!(run(241000, &[w.clone()], Some("other")), State::Sent);
        assert_eq!(run(301000, &[w.clone()], Some("other")), State::Pending);
        assert_eq!(run(302000, &[w.clone()], Some(&w.app.id)), State::Active);
        assert_eq!(events, [(1, Action::Close)]);
    }
    #[test]
    fn pid_reuse_and_protected_sibling() {
        let mut a = fake(3);
        let mut b = fake(4);
        let mut rule = Rule::new(a.app.clone(), 1);
        for time in [0, 60000, 120000, 180000] {
            if time == 60000 {
                a.pid += 1
            }
            b.protected = time == 120000;
            process_rule(
                &mut rule,
                &[a.clone(), b.clone()],
                Some("other"),
                time,
                time == 180000,
                |_| false,
                |_, _| panic!("unsafe dispatch"),
            );
        }
        assert_eq!(rule.state, State::Protected);
    }
    #[test]
    fn automatic_exclusions() {
        for p in [
            "C:/Windows/taskmgr.exe",
            "D:/Games/Sample.exe",
            "C:/Test/obs64.exe",
            "C:/Test/PowerToys.Run.exe",
            "C:/Programs/Quitter.exe",
        ] {
            assert!(!automatic(&App::exe(p)))
        }
        for p in [
            "C:/Windows/explorer.exe",
            "D:/Games/Steam.exe",
            "C:/Apps/Example.exe",
        ] {
            assert!(automatic(&App::exe(p)))
        }
    }
    #[test]
    fn late_review_never_overwrites_a_manual_change() {
        let path = std::env::temp_dir().join(format!("quit-{}-unwritten.json", std::process::id()));
        let mut c = Config::load(path, false, 0).unwrap();
        let app = fake(1).app;
        assert!(c.add(app.clone(), true));
        c.rules[0].app.name = "Custom".into();
        assert!(!apply_review(&mut c, vec![(app, None)]));
        assert_eq!(c.rules.len(), 1);
        let mut runtime = Runtime::default();
        assert!(!runtime.tick(&mut c, true));
        assert_eq!(c.rules[0].state, State::Paused);
    }
}
