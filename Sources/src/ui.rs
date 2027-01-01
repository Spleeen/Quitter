// Quitter - interactions natives, menus, fichiers et fenêtres secondaires.
// Révision : 01/01/2027. Usage : module interne de Quitter.
use super::*;
use crate::feedback::{Hint, Hints};
use std::collections::{BTreeSet, HashMap};
use std::sync::mpsc::{Receiver, channel};
use windows_sys::Win32::UI::Controls::{EM_SETLIMITTEXT, EM_SETSEL, WM_MOUSELEAVE};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    Settings,
    Delay,
    Pick,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Hit {
    #[default]
    None,
    Search,
    Clear,
    Tool(usize),
    Header(usize),
    Resize(usize),
    Row(usize, usize),
    Field(usize),
    Accept,
    Cancel,
    About,
    Bar,
}
pub const SETTINGS_HEIGHT: i32 = 470;
pub const FOOTER: i32 = SETTINGS_HEIGHT - 52;
pub const FIELD_Y: [i32; 7] = [54, 98, 218, 340, 370, 290, 146];
pub const FIELD_ORDER: [usize; 7] = [0, 1, 6, 2, 5, 3, 4];
pub struct View {
    pub keyboard: bool,
    hints: Option<Hints>,
    pub hnd: HWND,
    pub page: Page,
    pub w: i32,
    pub h: i32,
    pub dpi: i32,
    pub rows: Vec<usize>,
    pub query: String,
    pub selected: BTreeSet<String>,
    pub scroll: i32,
    pub hot: Hit,
    pub focus: Hit,
    pub editing: bool,
    pub marker: Option<i32>,
    pub start: bool,
    pub auto: bool,
    pub tips: bool,
    pub threshold: u64,
    pub delay: u32,
    original: (u32, bool, bool),
    anchor: Option<usize>,
    drag: Option<(Hit, i32, i32, i32)>,
    edit: HWND,
    edit_font: HFONT,
}
impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            if !self.edit.is_null() && IsWindow(self.edit) != 0 {
                DestroyWindow(self.edit);
            }
            if !self.edit_font.is_null() {
                DeleteObject(self.edit_font);
            }
        }
    }
}
impl View {
    pub unsafe fn new(hnd: HWND, page: Page, c: &Config, test: bool) -> Self {
        let start = page == Page::Settings && !test && platform::startup();
        let mut v = Self {
            keyboard: false,
            hints: (!test).then(|| Hints::new(hnd)),
            hnd,
            page,
            w: 0,
            h: 0,
            dpi: 96,
            rows: Vec::new(),
            query: String::new(),
            selected: BTreeSet::new(),
            scroll: 0,
            hot: Hit::None,
            focus: if page == Page::Settings {
                Hit::Field(0)
            } else {
                Hit::None
            },
            editing: false,
            marker: None,
            start,
            auto: c.auto,
            tips: c.tips,
            threshold: c.threshold,
            delay: c.delay,
            original: (c.theme, c.en, start),
            anchor: None,
            drag: None,
            edit: null_mut(),
            edit_font: null_mut(),
        };
        v.size();
        v
    }
    unsafe fn size(&mut self) {
        self.dpi = GetDpiForWindow(self.hnd).max(96) as i32;
        let mut r = RECT::default();
        GetClientRect(self.hnd, &mut r);
        self.w = self.logical(r.right);
        self.h = self.logical(r.bottom);
    }
    fn logical(&self, n: i32) -> i32 {
        (n * 96 + self.dpi / 2) / self.dpi
    }
    pub(crate) fn px(&self, n: i32) -> i32 {
        (n * self.dpi + 48) / 96
    }
    pub fn search_end(&self) -> i32 {
        if self.page == Page::Pick {
            self.w - 16
        } else {
            self.w - 205
        }
    }
    pub fn tools(&self) -> [i32; 4] {
        [self.w - 175, self.w - 135, self.w - 87, self.w - 34]
    }
    pub fn top(&self) -> i32 {
        if self.page == Page::Pick { 64 } else { 101 }
    }
    pub fn bottom(&self) -> i32 {
        self.h - if self.page == Page::Pick { 64 } else { 12 }
    }
    pub fn max_scroll(&self) -> i32 {
        (44 * self.rows.len() as i32 - self.bottom() + self.top()).max(0)
    }
    pub fn thumb(&self) -> (i32, i32) {
        let h = (self.bottom() - self.top() - 6).max(28);
        let len = ((h as i64 * h as i64) / (h as i64 + self.max_scroll() as i64)) as i32;
        let len = len.max(28);
        (
            self.top()
                + 3
                + ((self.scroll as i64 * (h - len) as i64) / self.max_scroll().max(1) as i64)
                    as i32,
            len,
        )
    }
    pub fn columns(&self, c: &Config) -> [(usize, i32, i32); 5] {
        let min = [112, 84, 108, 100, 40];
        let mut widths = [c.name_width, c.widths[0], c.widths[1], c.widths[2], 40];
        let mut order = c.order.map(|i| i as usize);
        if order[4] != 4 {
            order = [0, 1, 2, 3, 4];
        }
        if c.rules.iter().any(|r| r.action == Action::Tray) {
            widths[2] = widths[2].max(166)
        }
        let first = order[0];
        widths[first] = min[first];
        for i in 0..5 {
            widths[i] = widths[i].max(min[i])
        }
        let mut spare =
            self.w - 32 - if self.max_scroll() > 0 { 12 } else { 0 } - widths.iter().sum::<i32>();
        for &i in order[1..4].iter().rev() {
            let cut = (-spare).clamp(0, widths[i] - min[i]);
            widths[i] -= cut;
            spare += cut;
        }
        widths[first] += spare.max(0);
        let mut x = 16;
        order.map(|i| {
            let a = (i, x, widths[i]);
            x += widths[i];
            a
        })
    }
    pub fn about_rect(&self, en: bool) -> i32 {
        if en { 59 } else { 77 }
    }
    pub fn ok_rect(&self, en: bool) -> i32 {
        if en { 322 } else { 284 }
    }
    pub fn update(&mut self, ui: &Ui) {
        let q = self.query.to_lowercase();
        let q = q.trim();
        self.rows = if self.page == Page::Pick {
            ui.apps
                .iter()
                .enumerate()
                .filter(|(_, a)| a.name.to_lowercase().contains(q))
                .map(|(i, _)| i)
                .collect()
        } else {
            ui.c.rules
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    r.app.name.to_lowercase().contains(q) || r.app.path.to_lowercase().contains(q)
                })
                .map(|(i, _)| i)
                .collect()
        };
        self.scroll = self.scroll.clamp(0, self.max_scroll());
    }
    pub(crate) fn hit(&self, c: &Config, x: i32, y: i32) -> Hit {
        use Hit::*;
        match self.page {
            Page::Delay => {
                return if (92..124).contains(&y) {
                    match x {
                        118..=198 => Cancel,
                        208..=288 => Accept,
                        _ => None,
                    }
                } else {
                    None
                };
            }
            Page::Settings => {
                if (FOOTER..FOOTER + 32).contains(&y) {
                    return if (24..24 + self.about_rect(c.en)).contains(&x) {
                        About
                    } else if (self.ok_rect(c.en)..374).contains(&x) {
                        Accept
                    } else if (381..440).contains(&x) {
                        Cancel
                    } else {
                        None
                    };
                }
                if (24..440).contains(&x) {
                    for k in FIELD_ORDER {
                        let check = matches!(k, 2 | 3 | 6);
                        if (check || x >= 228)
                            && (k != 4 || self.auto)
                            && (FIELD_Y[k]..FIELD_Y[k] + if check { 24 } else { 36 }).contains(&y)
                        {
                            return Field(k);
                        }
                    }
                }
                return None;
            }
            _ => {}
        }
        if (16..52).contains(&y) {
            if (16..self.search_end()).contains(&x) {
                return if !self.query.is_empty() && x >= self.search_end() - 24 {
                    Clear
                } else {
                    Search
                };
            }
            if self.page == Page::Main {
                for (i, pos) in self.tools().iter().enumerate() {
                    if (x - pos).abs() < 18 {
                        return Tool(i);
                    }
                }
            }
        }
        if self.page == Page::Pick && (self.h - 48..self.h - 16).contains(&y) {
            if (self.w - 172..self.w - 16).contains(&x) {
                return Accept;
            }
            if (self.w - 272..self.w - 180).contains(&x) {
                return Cancel;
            }
        }
        if x < 16 || x >= self.w - 16 || y < 64 || y >= self.bottom() {
            return None;
        }
        if self.max_scroll() > 0 && x > self.w - 28 && y >= self.top() {
            return Bar;
        }
        let mut col = 0;
        if self.page == Page::Main {
            for (i, left, width) in self.columns(c) {
                if y < self.top() && i < 4 && (x - left - width).abs() <= 3 {
                    return Resize(i);
                }
                if (left..left + width).contains(&x) {
                    col = i;
                    break;
                }
            }
            if y < self.top() {
                return if col == 4 { None } else { Header(col) };
            }
        }
        let k = ((y - self.top() + self.scroll) / 44) as usize;
        self.rows.get(k).map(|&i| Row(i, col)).unwrap_or(None)
    }
    unsafe fn edit_value(&self) -> String {
        let mut b = vec![0u16; GetWindowTextLengthW(self.edit).clamp(0, 512) as usize + 1];
        GetWindowTextW(self.edit, b.as_mut_ptr(), b.len() as i32);
        text(&b)
    }
    unsafe fn end_edit(&mut self) {
        if !self.editing {
            return;
        }
        let s = self.edit_value();
        if self.page == Page::Settings {
            if let Ok(n) = s.parse::<u64>() {
                if self.focus == Hit::Field(4) {
                    self.threshold = n.clamp(100, 65536)
                } else {
                    self.delay = n.clamp(1, 10080) as u32
                }
            }
        } else if self.page != Page::Delay {
            self.query = s
        }
        self.editing = false;
        if let Some(hints) = &mut self.hints {
            hints.clear()
        }
        DestroyWindow(self.edit);
        self.edit = null_mut();
        DeleteObject(self.edit_font);
        self.edit_font = null_mut();
    }
    unsafe fn begin_edit(&mut self) {
        if self.editing {
            return;
        }
        let (x, y, width, value, numeric) = match self.page {
            Page::Settings => {
                if self.focus == Hit::Field(4) {
                    (239, FIELD_Y[4] + 8, 174, self.threshold.to_string(), true)
                } else {
                    (239, FIELD_Y[5] + 8, 174, self.delay.to_string(), true)
                }
            }
            Page::Delay => (28, 50, 250, self.delay.to_string(), true),
            _ => (53, 24, self.search_end() - 80, self.query.clone(), false),
        };
        let style = WS_CHILD
            | WS_VISIBLE
            | WS_TABSTOP
            | ES_AUTOHSCROLL as u32
            | if numeric { ES_NUMBER as u32 } else { 0 };
        self.edit = CreateWindowExW(
            0,
            wide("EDIT").as_ptr(),
            wide(&value).as_ptr(),
            style,
            self.px(x),
            self.px(y),
            self.px(width.max(12)),
            self.px(20),
            self.hnd,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if self.edit.is_null() {
            return;
        }
        self.editing = true;
        self.edit_font = paint::font(self.dpi, 12, false, false);
        SendMessageW(self.edit, WM_SETFONT, self.edit_font as usize, 1);
        // Match the native caret and text baseline to the centre of the painted field.
        let dc = GetDC(self.edit);
        if !dc.is_null() {
            let prev = SelectObject(dc, self.edit_font);
            let mut metrics = TEXTMETRICW::default();
            if GetTextMetricsW(dc, &mut metrics) != 0 {
                let height = metrics.tmHeight;
                SetWindowPos(
                    self.edit,
                    null_mut(),
                    self.px(x),
                    self.px(y + 10) - (height + 1) / 2,
                    self.px(width.max(12)),
                    height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            SelectObject(dc, prev);
            ReleaseDC(self.edit, dc);
        }
        SendMessageW(self.edit, EM_SETLIMITTEXT, if numeric { 5 } else { 512 }, 0);
        SetFocus(self.edit);
        SendMessageW(self.edit, EM_SETSEL, 0, -1);
    }
}
pub struct Ui {
    pub c: Config,
    pub apps: Vec<App>,
    pub usage: Vec<(bool, u64)>,
    pub inbox: Option<Receiver<Vec<(App, bool, u64)>>>,
    pub icons: HashMap<(String, String, i32), icons::Icon>,
    pub paused: bool,
    pub sort: (usize, bool),
    pub dark: bool,
    pub tray: bool,
    pub views: Vec<View>,
    pub test: bool,
    main: HWND,
    taskbar: u32,
    runtime: runtime::Runtime,
    edit_brush: HBRUSH,
    failed: bool,
}
impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.edit_brush);
        }
    }
}
impl Ui {
    pub unsafe fn new(h: HWND, c: Config, test: bool) -> Self {
        let main = View::new(h, Page::Main, &c, test);
        let mut ui = Self {
            c,
            main: h,
            apps: Vec::new(),
            usage: Vec::new(),
            inbox: None,
            icons: HashMap::new(),
            paused: false,
            sort: (usize::MAX, true),
            dark: false,
            tray: false,
            views: vec![],
            test,
            taskbar: if test {
                0
            } else {
                RegisterWindowMessageW(wide("TaskbarCreated").as_ptr())
            },
            runtime: Default::default(),
            edit_brush: null_mut(),
            failed: false,
        };
        let mut main = main;
        main.update(&ui);
        ui.views.push(main);
        ui.theme();
        ui
    }
    pub fn tr<'a>(&self, fr: &'a str, en: &'a str) -> &'a str {
        if self.c.en { en } else { fr }
    }
    pub fn action(&self, act: Action, a: &App) -> &'static str {
        match act {
            Action::Close if engine::web(&a.id) => self.tr("Fermer la fenêtre", "Close window"),
            Action::Close => self.tr("Fermer", "Close"),
            Action::Minimize => self.tr("Réduire", "Minimize"),
            Action::Tray => self.tr("Zone de notification", "Notification area"),
        }
    }
    unsafe fn theme(&mut self) {
        self.dark = match self.c.theme {
            1 => false,
            2 => true,
            _ => !self.test && system_dark(),
        };
        if !self.edit_brush.is_null() {
            DeleteObject(self.edit_brush);
        }
        self.edit_brush = CreateSolidBrush(paint::rgb(paint::palette(self.dark).surface));
        for v in &self.views {
            self.frame(v.hnd);
            InvalidateRect(v.hnd, null(), 0);
        }
    }
    unsafe fn frame(&self, h: HWND) {
        let b = self.dark as i32;
        DwmSetWindowAttribute(
            h,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&b as *const i32).cast(),
            4,
        );
    }
    unsafe fn save(&mut self) {
        if self.test {
            return;
        }
        if self.c.save().is_err() {
            if !self.failed {
                self.failed = true;
                warning(self.main,self.tr("Les règles ont changé ou ne peuvent pas être enregistrées. Le fichier est conservé.","Rules changed on disk or could not be saved. The original file was kept."))
            }
        } else {
            self.failed = false
        }
    }
    unsafe fn open(&mut self, v: &View, page: Page) {
        if self.test {
            return;
        }
        let (title, w, h) = match page {
            Page::Settings => (self.tr("Paramètres", "Settings"), 464, SETTINGS_HEIGHT),
            Page::Pick => (self.tr("Ajouter des applications", "Add apps"), 560, 550),
            Page::Delay => (self.tr("Délai", "Delay"), 308, 144),
            _ => return,
        };
        let win = create(
            v.hnd,
            &format!("{} - Quitter {}", title, env!("CARGO_PKG_VERSION")),
            w,
            h,
        );
        if win.is_null() {
            return;
        }
        let mut child = View::new(win, page, &self.c, false);
        if page == Page::Pick {
            self.apps.clear();
            let (tx, rx) = channel();
            self.inbox = Some(rx);
            std::thread::spawn(move || {
                let _ = tx.send(platform::apps_with_usage());
            });
        }
        if page == Page::Delay {
            child.selected = v.selected.clone();
            if let Some(r) = self
                .c
                .rules
                .iter()
                .find(|r| child.selected.contains(&r.app.id))
            {
                child.delay = r.delay
            }
        }
        child.update(self);
        self.frame(win);
        EnableWindow(v.hnd, 0);
        ShowWindow(win, SW_SHOW);
        if page == Page::Delay {
            child.begin_edit()
        }
        self.announce(&mut child);
        self.views.push(child);
    }
    unsafe fn close(&mut self, v: &mut View, ok: bool) -> bool {
        if v.page == Page::Main {
            if self.tray {
                ShowWindow(v.hnd, SW_HIDE);
            } else if !self.test {
                PostQuitMessage(0)
            }
            return false;
        }
        if v.page == Page::Delay && ok {
            let Ok(n) = v.edit_value().parse::<u32>() else {
                return false;
            };
            if !(1..=10080).contains(&n) {
                return false;
            }
            self.apply(&v.selected, Some(n), None);
        }
        v.end_edit();
        if v.page == Page::Settings {
            if ok {
                if !self.test && v.start != v.original.2 && !platform::set_startup(v.start) {
                    warning(
                        v.hnd,
                        self.tr(
                            "Windows n’a pas enregistré cette préférence.",
                            "Windows could not save this preference.",
                        ),
                    );
                    return false;
                }
                self.c.auto = v.auto;
                self.c.tips = v.tips;
                for view in &mut self.views {
                    view.tips = v.tips;
                    if let Some(hints) = &mut view.hints {
                        hints.hover("");
                    }
                }
                self.c.threshold = v.threshold;
                self.c.delay = v.delay;
                self.save()
            } else {
                self.c.theme = v.original.0;
                self.c.en = v.original.1
            }
            self.theme()
        }
        if v.page == Page::Pick {
            self.inbox = None;
            if ok {
                for a in &self.apps {
                    if v.selected.contains(&a.id) {
                        self.c.add(a.clone(), true);
                    }
                }
                self.save()
            }
            self.apps.clear()
        }
        v.hints.take();
        EnableWindow(self.main, 1);
        DestroyWindow(v.hnd);
        if !self.test {
            SetForegroundWindow(self.main);
        }
        PostMessageW(self.main, REFRESH, 0, 0);
        true
    }
    pub(crate) unsafe fn apply(
        &mut self,
        selected: &BTreeSet<String>,
        delay: Option<u32>,
        action: Option<Action>,
    ) {
        for r in &mut self.c.rules {
            if !selected.contains(&r.app.id) {
                continue;
            }
            if let Some(d) = delay {
                r.delay = d.clamp(1, 10080)
            }
            if let Some(a) = action {
                if a == Action::Close && !engine::can_close(&r.app.id, &r.app.path) {
                    continue;
                }
                if a == Action::Tray && !platform::tray_supported(&r.app) {
                    continue;
                }
                r.action = a;
            }
            r.handles.clear();
            r.timer = Default::default();
            r.state = State::Protected;
        }
        self.save()
    }
    unsafe fn choice(&mut self, v: &View, i: usize, col: usize) {
        let Some(pos) = v.rows.iter().position(|&n| n == i) else {
            return;
        };
        let Some(r) = self.c.rules.get(i) else { return };
        let x = v.px(v
            .columns(&self.c)
            .iter()
            .find(|(k, _, _)| *k == col)
            .unwrap()
            .1);
        let y = v.px(v.top() + (pos as i32 + 1) * 44 - v.scroll);
        let selected = || {
            self.c
                .rules
                .iter()
                .filter(|r| v.selected.contains(&r.app.id))
        };
        if col == 1 {
            let mut values = vec![
                1, 2, 3, 5, 10, 15, 20, 30, 45, 60, 90, 120, 180, 240, r.delay,
            ];
            values.sort();
            values.dedup();
            let labels: Vec<_> = values.iter().map(|n| format!("{n} min")).collect();
            let mut items: Vec<_> = values
                .iter()
                .zip(&labels)
                .map(|(&n, s)| (n, s.as_str(), selected().all(|r| r.delay == n), true))
                .collect();
            items.push((0, "", false, true));
            items.push((10081, self.tr("Personnalisé…", "Custom…"), false, true));
            match popup::show(v.hnd, x, y, self.dark, &items) {
                0 => {}
                10081 => self.open(v, Page::Delay),
                n => self.apply(&v.selected, Some(n), None),
            }
        } else {
            let allow = selected().all(|r| engine::can_close(&r.app.id, &r.app.path));
            let mut items = vec![(
                1,
                self.action(Action::Minimize, &r.app),
                selected().all(|r| r.action == Action::Minimize),
                true,
            )];
            if selected().all(|r| platform::tray_supported(&r.app)) {
                items.push((
                    2,
                    self.action(Action::Tray, &r.app),
                    selected().all(|r| r.action == Action::Tray),
                    true,
                ))
            }
            items.push((
                3,
                if allow {
                    self.action(Action::Close, &r.app)
                } else {
                    self.tr("Fermer - Application protégée", "Close - Protected app")
                },
                selected().all(|r| r.action == Action::Close),
                allow,
            ));
            let a = match popup::show(v.hnd, x, y, self.dark, &items) {
                1 => Action::Minimize,
                2 => Action::Tray,
                3 if allow => Action::Close,
                _ => return,
            };
            self.apply(&v.selected, None, Some(a))
        }
    }

    unsafe fn import(&mut self, paths: Vec<String>) {
        if self.test {
            return;
        }
        let mut changed = false;
        for path in paths {
            if let Some(a) = platform::resolve(&path) {
                changed |= self.c.add(a, true)
            }
        }
        if changed {
            self.save()
        } else {
            warning(
                self.main,
                self.tr(
                    "Choisis un .exe ou .lnk local qui n’est pas encore dans la liste.",
                    "Choose a local .exe or .lnk file that isn't already on the list.",
                ),
            )
        }
    }
    unsafe fn browse(&mut self) {
        if self.test {
            return;
        }
        let filter = wide("Applications (*.exe, *.lnk)\0*.exe;*.lnk\0");
        let mut paths = vec![0u16; 65536];
        let mut of = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.main,
            lpstrFilter: filter.as_ptr(),
            lpstrFile: paths.as_mut_ptr(),
            nMaxFile: paths.len() as u32,
            Flags: OFN_EXPLORER
                | OFN_NOCHANGEDIR
                | OFN_FILEMUSTEXIST
                | OFN_ALLOWMULTISELECT
                | OFN_NODEREFERENCELINKS,
            ..Default::default()
        };
        if GetOpenFileNameW(&mut of) != 0 {
            let parts: Vec<String> = paths
                .split(|c| *c == 0)
                .take_while(|s| !s.is_empty())
                .map(String::from_utf16_lossy)
                .collect();
            self.import(if parts.len() > 1 {
                parts[1..]
                    .iter()
                    .map(|name| format!("{}\\{}", parts[0], name))
                    .collect()
            } else {
                parts
            })
        }
    }
    fn id(&self, v: &View, i: usize) -> String {
        if v.page == Page::Pick {
            self.apps[i].id.clone()
        } else {
            self.c.rules[i].app.id.clone()
        }
    }
    fn select(&self, v: &mut View, i: usize, ctrl: bool, shift: bool) {
        let key = self.id(v, i);
        if !ctrl && !shift {
            v.selected.clear()
        }
        if shift && let Some(a) = v.anchor {
            for &n in &v.rows {
                if (a.min(i)..=a.max(i)).contains(&n) {
                    v.selected.insert(self.id(v, n));
                }
            }
        } else {
            if !ctrl || !v.selected.remove(&key) {
                v.selected.insert(key);
            }
            v.anchor = Some(i);
        }
    }
    fn sort_rows(&mut self, k: usize) {
        let asc = self.sort.0 != k || !self.sort.1;
        self.sort = (k, asc);
        self.c.rules.sort_by(|a, b| {
            let order = match k {
                1 => a.delay.cmp(&b.delay),
                2 => (a.action as u32).cmp(&(b.action as u32)),
                3 => a.label(self.c.en).cmp(&b.label(self.c.en)),
                _ => a.app.name.to_lowercase().cmp(&b.app.name.to_lowercase()),
            };
            if asc { order } else { order.reverse() }
        });
    }
    unsafe fn click(&mut self, v: &mut View, hit: Hit, x: i32, y: i32) -> bool {
        if v.page != Page::Delay && hit != Hit::Search {
            v.end_edit();
        }
        v.focus = hit;
        match hit {
            Hit::Accept | Hit::Cancel => return self.close(v, hit == Hit::Accept),
            Hit::Search => v.begin_edit(),
            Hit::Clear => {
                v.query.clear();
                v.scroll = 0
            }
            Hit::Tool(0) => self.open(v, Page::Pick),
            Hit::Tool(1) => self.browse(),
            Hit::Tool(2) => {
                self.paused = !self.paused;
                for r in &mut self.c.rules {
                    r.timer = Default::default();
                    r.handles.clear();
                    r.state = if self.paused {
                        State::Paused
                    } else {
                        State::Protected
                    }
                }
                if !self.test {
                    self.runtime.tick(&mut self.c, self.paused);
                }
            }
            Hit::Tool(3) => self.open(v, Page::Settings),
            Hit::Header(k) => {
                self.sort_rows(k);
                v.anchor = None;
                self.save()
            }
            Hit::Row(i, col) => {
                if v.page == Page::Pick {
                    self.select(v, i, true, down(VK_SHIFT))
                } else if i < self.c.rules.len() {
                    if col == 4 {
                        v.selected.remove(&self.c.rules[i].app.id);
                        self.c.remove(i);
                        v.focus = Hit::None;
                        self.save()
                    } else if matches!(col, 1 | 2) {
                        if !v.selected.contains(&self.c.rules[i].app.id) {
                            self.select(v, i, false, false)
                        }
                        self.choice(v, i, col)
                    }
                }
            }
            Hit::Field(k) => match k {
                0 => {
                    let id = popup::show(
                        v.hnd,
                        v.px(228),
                        v.px(90),
                        self.dark,
                        &[
                            (
                                1,
                                self.tr("Suivre le système", "Follow system"),
                                self.c.theme == 0,
                                true,
                            ),
                            (2, self.tr("Clair", "Light"), self.c.theme == 1, true),
                            (3, self.tr("Sombre", "Dark"), self.c.theme == 2, true),
                        ],
                    );
                    if id > 0 {
                        self.c.theme = id - 1;
                        self.theme();
                        self.frame(v.hnd)
                    }
                }
                1 => {
                    let id = popup::show(
                        v.hnd,
                        v.px(228),
                        v.px(134),
                        self.dark,
                        &[
                            (1, "Français", !self.c.en, true),
                            (2, "English", self.c.en, true),
                        ],
                    );
                    if id > 0 {
                        self.c.en = id == 2;
                        SetWindowTextW(
                            v.hnd,
                            wide(&format!(
                                "{} - Quitter {}",
                                self.tr("Paramètres", "Settings"),
                                env!("CARGO_PKG_VERSION")
                            ))
                            .as_ptr(),
                        );
                        InvalidateRect(self.main, null(), 0);
                    }
                }
                2 => v.start = !v.start,
                3 => v.auto = !v.auto,
                6 => v.tips = !v.tips,
                4 | 5 if x >= 416 => {
                    let base = FIELD_Y[k];
                    let diff = if y < base + 18 { 1 } else { -1 };
                    if k == 4 {
                        v.threshold = (v.threshold as i32 + diff).clamp(100, 65536) as u64
                    } else {
                        v.delay = (v.delay as i32 + diff).clamp(1, 10080) as u32
                    }
                }
                _ => v.begin_edit(),
            },
            Hit::About => self.about(v.hnd),
            _ => {}
        }
        false
    }
    unsafe fn about(&self, h: HWND) {
        if !self.test {
            crate::about::show(h, self.c.en, self.dark);
        }
    }
    unsafe fn drag(&mut self, v: &mut View, x: i32, y: i32, release: bool) -> bool {
        let Some((hit, sx, sy, old)) = v.drag else {
            return false;
        };
        if (x - sx).abs() < 4 && (y - sy).abs() < 4 {
            return false;
        }
        match hit {
            Hit::Resize(i) => {
                let cells = v.columns(&self.c);
                let Some(pos) = cells.iter().position(|(idx, _, _)| *idx == i) else {
                    return false;
                };
                if pos >= 4 {
                    return false;
                }
                let adj = cells[if pos < 3 { pos + 1 } else { 2 }].0;
                let mut widths = [0; 4];
                for &(col, _, width) in &cells[..4] {
                    widths[col] = width
                }
                let pair = widths[i] + widths[adj];
                let min = [112, 84, 108, 100];
                let next = (old + x - sx).clamp(min[i], (pair - min[adj]).clamp(min[i], 4096));
                widths[i] = next;
                widths[adj] = (pair - next).clamp(min[adj], 4096);
                self.c.name_width = widths[0];
                self.c.widths = [widths[1], widths[2], widths[3]];
                if release {
                    self.save()
                }
            }
            Hit::Header(i) => {
                if release && let Hit::Header(j) = v.hit(&self.c, x, 70) {
                    let order = &mut self.c.order;
                    let a = order.iter().position(|&n| n == i as i32).unwrap();
                    let b = order.iter().position(|&n| n == j as i32).unwrap();
                    if a < b {
                        order[a..=b].rotate_left(1)
                    } else {
                        order[b..=a].rotate_right(1)
                    }
                    self.save()
                }
            }
            Hit::Bar => {
                let size = (v.bottom() - v.top() - 6 - v.thumb().1).max(1);
                v.scroll = (old + ((y - sy) as i64 * v.max_scroll() as i64 / size as i64) as i32)
                    .clamp(0, v.max_scroll());
            }
            Hit::Row(_, 0) if v.page == Page::Main => {
                let pos =
                    ((y - v.top() + v.scroll + 22) / 44).clamp(0, v.rows.len() as i32) as usize;
                if release {
                    let dest = v.rows.get(pos).copied().unwrap_or(self.c.rules.len());
                    let idx = self.c.rules[..dest]
                        .iter()
                        .filter(|r| !v.selected.contains(&r.app.id))
                        .count();
                    let (moving, mut rest): (Vec<_>, Vec<_>) = self
                        .c
                        .rules
                        .drain(..)
                        .partition(|r| v.selected.contains(&r.app.id));
                    rest.splice(idx..idx, moving);
                    self.c.rules = rest;
                    self.sort.0 = usize::MAX;
                    v.focus = Hit::None;
                    self.save()
                } else {
                    v.marker = Some(v.top() + pos as i32 * 44 - v.scroll)
                }
            }
            _ => return false,
        }
        true
    }
    unsafe fn keyboard(&mut self, v: &mut View, key: u16) -> (bool, bool) {
        v.keyboard = true;
        let mut target = v.focus;
        let ctrl = !self.test && down(VK_CONTROL);
        let shift = !self.test && down(VK_SHIFT);
        if key == VK_ESCAPE {
            if v.page != Page::Main && !(v.page == Page::Pick && v.editing) {
                return (true, self.close(v, false));
            }
            if v.editing {
                v.end_edit();
                v.focus = v.rows.first().map_or(Hit::None, |&i| Hit::Row(i, 0));
            } else {
                v.selected.clear();
                v.focus = Hit::None;
            }
            SetFocus(v.hnd);
        } else if key == VK_TAB {
            if v.page != Page::Delay {
                v.end_edit();
            }
            let mut order = match v.page {
                Page::Settings => FIELD_ORDER
                    .into_iter()
                    .map(Hit::Field)
                    .chain([Hit::About, Hit::Accept, Hit::Cancel])
                    .collect::<Vec<_>>(),
                Page::Delay => vec![Hit::Accept, Hit::Cancel],
                Page::Pick => vec![Hit::Search, Hit::Accept, Hit::Cancel],
                Page::Main => vec![
                    Hit::Search,
                    Hit::Tool(0),
                    Hit::Tool(1),
                    Hit::Tool(2),
                    Hit::Tool(3),
                ],
            };
            if !v.auto {
                order.retain(|h| *h != Hit::Field(4))
            }
            if matches!(v.page, Page::Main | Page::Pick)
                && let Some(&i) = v.rows.first()
            {
                order.push(Hit::Row(i, 0))
            }
            if shift {
                order.reverse()
            }
            let pos = order
                .iter()
                .position(|h| *h == target)
                .map_or(0, |p| (p + 1) % order.len());
            v.focus = order[pos];
            SetFocus(v.hnd);
            if v.focus == Hit::Search {
                v.begin_edit()
            } else if let Hit::Row(i, _) = v.focus
                && v.page == Page::Main
            {
                self.select(v, i, false, false);
                v.scroll = 0;
            }
        } else if ctrl && key == VK_F && matches!(v.page, Page::Main | Page::Pick) {
            v.focus = Hit::Search;
            v.begin_edit();
            SendMessageW(v.edit, EM_SETSEL, 0, -1);
        } else if ctrl && key == VK_OEM_COMMA && v.page == Page::Main {
            self.open(v, Page::Settings)
        } else if v.editing
            && matches!(v.page, Page::Pick | Page::Main)
            && matches!(key, VK_DOWN | VK_RETURN)
            && !v.rows.is_empty()
        {
            v.end_edit();
            SetFocus(v.hnd);
            let i = v.rows[0];
            v.focus = Hit::Row(i, 0);
            if v.page == Page::Main {
                self.select(v, i, false, false)
            }
        } else if v.editing && key != VK_RETURN {
            return (false, false);
        } else if v.page == Page::Main && matches!(key, VK_F2 | VK_APPS)
            || v.page == Page::Main && key == VK_F10 && shift
        {
            self.edit_selected(v, if key == VK_F2 { 1 } else { 2 });
        } else if v.page == Page::Settings
            && matches!(v.focus, Hit::Field(4 | 5))
            && matches!(key, VK_UP | VK_DOWN)
        {
            let y = if v.focus == Hit::Field(4) {
                FIELD_Y[4]
            } else {
                FIELD_Y[5]
            };
            self.click(v, v.focus, 427, if key == VK_UP { y + 4 } else { y + 22 });
        } else if key == VK_RETURN || key == VK_SPACE {
            if v.page == Page::Delay && target != Hit::Cancel
                || key == VK_RETURN
                    && (v.page == Page::Pick || v.page == Page::Settings && v.editing)
                    && !matches!(target, Hit::Cancel | Hit::About)
            {
                target = Hit::Accept
            } else if let Hit::Row(i, 0 | 3) = target
                && v.page == Page::Main
            {
                target = Hit::Row(i, 2)
            } else if target == Hit::Search {
                v.end_edit();
                SetFocus(v.hnd);
                target = Hit::None
            }
            return (true, self.click(v, target, 0, 0));
        } else if ctrl && key == VK_A && matches!(v.page, Page::Main | Page::Pick) {
            for &i in &v.rows {
                v.selected.insert(self.id(v, i));
            }
        } else if key == VK_DELETE && v.page == Page::Main {
            for i in (0..self.c.rules.len()).rev() {
                if v.selected.contains(&self.c.rules[i].app.id) {
                    self.c.remove(i)
                }
            }
            v.selected.clear();
            v.focus = Hit::None;
            self.save();
        } else if matches!(
            key,
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END | VK_NEXT | VK_PRIOR
        ) && !v.rows.is_empty()
            && matches!(v.page, Page::Main | Page::Pick)
        {
            let mut col = 0;
            let mut pos = 0;
            if let Hit::Row(i, k) = target {
                pos = v.rows.iter().position(|n| *n == i).unwrap_or_default();
                col = k;
                match key {
                    VK_LEFT => col = col.saturating_sub(1),
                    VK_RIGHT => col = (col + 1).min(4),
                    VK_UP => pos = pos.saturating_sub(1),
                    VK_DOWN => pos += 1,
                    VK_HOME => pos = 0,
                    VK_END => pos = v.rows.len() - 1,
                    VK_NEXT => pos += 7,
                    VK_PRIOR => pos = pos.saturating_sub(7),
                    _ => {}
                }
            }
            pos = pos.min(v.rows.len() - 1);
            let i = v.rows[pos];
            v.focus = Hit::Row(i, col);
            if v.page == Page::Main && !ctrl {
                self.select(v, i, false, shift)
            }
            let y = pos as i32 * 44;
            v.scroll = v.scroll.min(y).max(y + 44 - v.bottom() + v.top());
        } else {
            return (false, false);
        }
        (true, false)
    }
    pub unsafe fn key(&mut self, h: HWND, key: u16) -> bool {
        let Some(mut v) = self.views.pop() else {
            return false;
        };
        if v.hnd != h && v.edit != h {
            self.views.push(v);
            return false;
        }
        let index = self.views.len();
        let (done, closed) = self.keyboard(&mut v, key);
        if !closed {
            v.update(self);
            if done {
                self.announce(&mut v);
                InvalidateRect(v.hnd, null(), 0);
            }
            self.views.insert(index, v)
        }
        done
    }

    pub unsafe fn message(&mut self, h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
        let index = self.views.iter().position(|v| v.hnd == h)?;
        if msg == WM_PAINT {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            if !dc.is_null() {
                let mut v = self.views.remove(index);
                v.size();
                let mem = CreateCompatibleDC(dc);
                let bmp = CreateCompatibleBitmap(dc, v.px(v.w + 1), v.px(v.h + 1));
                if !mem.is_null() && !bmp.is_null() {
                    let old = SelectObject(mem, bmp);
                    paint::draw(mem, v.dpi, self, &v);
                    BitBlt(dc, 0, 0, v.px(v.w + 1), v.px(v.h + 1), mem, 0, 0, SRCCOPY);
                    SelectObject(mem, old);
                }
                DeleteObject(bmp);
                DeleteDC(mem);
                self.views.insert(index, v);
            }
            EndPaint(h, &ps);
            return Some(0);
        }
        if msg == WM_CTLCOLOREDIT {
            let p = paint::palette(self.dark);
            SetTextColor(w as HDC, paint::rgb(p.fg));
            SetBkColor(w as HDC, paint::rgb(p.surface));
            return Some(self.edit_brush as isize);
        }
        if msg == WM_TIMER && h == self.main && !self.test {
            if w == 2 {
                if let Some(rx) = &self.inbox {
                    match rx.try_recv() {
                        Ok(list) => {
                            (self.apps, self.usage) =
                                list.into_iter().map(|(a, b, c)| (a, (b, c))).unzip();
                            self.inbox = None;
                            if let Some(v) = self.views.last() {
                                PostMessageW(v.hnd, REFRESH, 0, 0);
                            }
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => self.inbox = None,
                        _ => {}
                    }
                }
            }
            if self.views.len() == 1 && self.views[0].drag.is_none() {
                let changed = if w == 1 {
                    self.runtime.tick(&mut self.c, self.paused)
                } else {
                    self.runtime.poll(&mut self.c, self.paused)
                };
                if changed {
                    self.save()
                }
                if changed || self.runtime.just_sampled {
                    PostMessageW(h, REFRESH, 0, 0);
                }
            }
            return Some(0);
        }
        if msg == self.taskbar && msg != 0 && h == self.main {
            self.tray = tray(h, NIM_ADD);
            if !self.tray {
                reveal(h)
            }
            return Some(0);
        }
        if msg == REVEAL || msg == TRAY && matches!(l as u32, WM_LBUTTONUP | WM_LBUTTONDBLCLK) {
            if let Some(v) = self.views.last() {
                reveal(v.hnd)
            }
            return Some(0);
        }
        if msg == TRAY && l as u32 == WM_RBUTTONUP {
            if self.views.len() > 1 {
                reveal(self.views.last().unwrap().hnd);
                return Some(0);
            }
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            ScreenToClient(h, &mut pt);
            SetForegroundWindow(h);
            let id = popup::show(
                h,
                pt.x,
                pt.y,
                self.dark,
                &[
                    (1, self.tr("Ouvrir Quitter", "Open Quitter"), false, true),
                    (2, self.tr("Paramètres", "Settings"), false, true),
                    (
                        3,
                        self.tr("À propos de Quitter", "About Quitter"),
                        false,
                        true,
                    ),
                    (0, "", false, true),
                    (
                        4,
                        self.tr("Quitter complètement", "Exit Quitter"),
                        false,
                        true,
                    ),
                ],
            );
            match id {
                1 => reveal(h),
                2 => {
                    reveal(h);
                    PostMessageW(h, RUN_CMD, 3, 0);
                }
                3 => self.about(h),
                4 => PostQuitMessage(0),
                _ => {}
            }
            return Some(0);
        }
        if !matches!(
            msg,
            WM_CLOSE
                | REFRESH
                | WM_RBUTTONUP
                | WM_DROPFILES
                | WM_MOUSEWHEEL
                | WM_LBUTTONDOWN
                | WM_LBUTTONUP
                | WM_MOUSEMOVE
                | WM_MOUSELEAVE
                | WM_CAPTURECHANGED
                | RUN_CMD
        ) {
            return None;
        }
        let mut v = self.views.remove(index);
        let (x, y) = (
            v.logical(l as i16 as i32),
            v.logical((l >> 16) as i16 as i32),
        );
        let hit = v.hit(&self.c, x, y);
        let mut closed = false;
        let mut redraw = true;
        let mut rebuild = true;
        match msg {
            WM_CLOSE => closed = self.close(&mut v, false),
            REFRESH => {
                v.size();
                if w == 1 && v.editing && matches!(v.page, Page::Main | Page::Pick) {
                    v.query = v.edit_value();
                    v.scroll = 0;
                    v.selected.clear();
                    v.focus = Hit::Search;
                }
                if w == 2 && v.editing && v.page != Page::Delay && GetFocus() != v.edit {
                    v.end_edit()
                }
                if w == 0 && self.c.theme == 0 && !self.test && self.dark != system_dark() {
                    self.theme();
                    self.frame(h)
                }
            }
            RUN_CMD => closed = self.click(&mut v, Hit::Tool(w), 0, 0),
            WM_DROPFILES => {
                let drop = w as HDROP;
                let n = DragQueryFileW(drop, u32::MAX, null_mut(), 0);
                let mut paths = Vec::new();
                for i in 0..n.min(512) {
                    let len = DragQueryFileW(drop, i, null_mut(), 0);
                    if len > 32767 {
                        continue;
                    }
                    let mut b = vec![0u16; len as usize + 1];
                    DragQueryFileW(drop, i, b.as_mut_ptr(), len + 1);
                    paths.push(text(&b))
                }
                DragFinish(drop);
                if self.views.is_empty() {
                    self.import(paths)
                }
            }
            WM_MOUSEWHEEL => {
                v.scroll =
                    (v.scroll - ((w >> 16) as i16 as i32) * 132 / 120).clamp(0, v.max_scroll());
                v.hot = Hit::None;
            }
            WM_MOUSELEAVE => {
                v.hot = Hit::None;
                rebuild = false
            }
            WM_CAPTURECHANGED => {
                v.drag = None;
                v.marker = None
            }
            WM_RBUTTONUP => {
                if let Hit::Row(i, _) = hit
                    && v.page == Page::Main
                {
                    if !v.selected.contains(&self.id(&v, i)) {
                        self.select(&mut v, i, false, false)
                    }
                    v.focus = Hit::Row(i, 2);
                    self.edit_selected(&mut v, 2);
                }
            }
            WM_LBUTTONDOWN => {
                v.keyboard = false;
                if hit != Hit::Search && v.page != Page::Delay {
                    v.end_edit();
                    SetFocus(h);
                }
                let old = match hit {
                    Hit::Resize(i) => {
                        v.columns(&self.c)
                            .iter()
                            .find(|(k, _, _)| *k == i)
                            .unwrap()
                            .2
                    }
                    _ => v.scroll,
                };
                if let Hit::Row(i, col) = hit
                    && v.page == Page::Main
                {
                    let ctrl = down(VK_CONTROL);
                    let shift = down(VK_SHIFT);
                    if !v.selected.contains(&self.id(&v, i)) || ctrl || shift || col == 3 {
                        self.select(&mut v, i, ctrl, shift)
                    }
                    v.focus = hit;
                    if ctrl || shift {
                        v.update(self);
                        self.views.insert(index, v);
                        InvalidateRect(h, null(), 0);
                        return Some(0);
                    }
                }
                if hit == Hit::Bar {
                    let (sy, len) = v.thumb();
                    if y < sy || y > sy + len {
                        v.scroll = (v.scroll
                            + if y < sy { -1 } else { 1 } * (v.bottom() - v.top()))
                        .clamp(0, v.max_scroll());
                    }
                }
                v.drag = Some((hit, x, y, old));
                self.show_tip(&mut v);
                SetCapture(h);
            }
            WM_LBUTTONUP => {
                let moved = self.drag(&mut v, x, y, true);
                let start = v.drag.take();
                v.marker = None;
                ReleaseCapture();
                if !moved && start.is_some_and(|(k, _, _, _)| k == hit) {
                    closed = self.click(&mut v, hit, x, y)
                }
            }
            WM_MOUSEMOVE => {
                let mut t = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: h,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut t);
                if matches!(hit, Hit::Resize(_)) {
                    SetCursor(LoadCursorW(null_mut(), IDC_SIZEWE));
                } else if matches!(
                    hit,
                    Hit::Tool(_)
                        | Hit::Field(_)
                        | Hit::Accept
                        | Hit::Cancel
                        | Hit::About
                        | Hit::Row(_, 1 | 2 | 4)
                ) {
                    SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                }
                redraw = self.drag(&mut v, x, y, false) || v.hot != hit;
                v.hot = hit;
                rebuild = false
            }
            _ => {}
        }
        if !closed {
            if rebuild {
                v.update(self)
            }
            if msg == WM_MOUSELEAVE || msg == WM_MOUSEMOVE && redraw {
                self.show_tip(&mut v)
            }
            if msg == WM_LBUTTONUP {
                self.announce(&mut v);
            }
            self.views.insert(index, v);
            if redraw {
                InvalidateRect(h, null(), 0);
            }
        }
        Some(0)
    }
}
unsafe fn down(k: u16) -> bool {
    GetKeyState(k as i32) < 0
}

#[cfg(test)]
pub unsafe fn exercise(ui: &mut Ui, main: &mut View, panel: &mut View) {
    let before = ui.c.rules.clone();
    let expected: Vec<_> = before.iter().map(|r| r.app.id.clone()).collect();
    for width in [620, 710, 960] {
        main.w = width;
        let cols = main.columns(&ui.c);
        assert_eq!(cols.iter().map(|(_, _, w)| w).sum::<i32>(), width - 32);
        assert_eq!(cols[4], (4, width - 56, 40));
        for (i, x, w) in cols {
            assert_eq!(main.hit(&ui.c, x + w / 2, 115), Hit::Row(0, i))
        }
    }
    main.w = 620;
    ui.select(main, 1, false, false);
    ui.select(main, 3, false, true);
    assert_eq!(main.selected.len(), 3);
    assert!(!ui.hint(main, Hit::Row(1, 1)).text().is_empty());
    assert!(ui.hint(main, Hit::Tool(3)).text().contains("Ctrl+,"));
    assert!(ui.hint(main, Hit::Row(0, 2)).text().contains("save"));
    let com = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
    {
        let mut hints = Hints::new(main.hnd);
        assert!(hints.installed(), "tooltip registration");
        let hint = ui.hint(main, Hit::Row(1, 1));
        hints.hover(&hint.text());
        assert!(hints.announce(main.hnd, hint), "MSAA properties");
        hints.clear();
    }
    if com >= 0 {
        CoUninitialize()
    }
    assert_eq!(ui.keyboard(main, VK_F2), (true, false));
    assert!(matches!(main.focus, Hit::Row(1, 1)));
    let widths = main.columns(&ui.c);
    let current = ui.c.widths;
    let name = ui.c.name_width;
    main.drag = Some((Hit::Resize(1), 276, 75, widths[1].2));
    ui.drag(main, 298, 75, true);
    let updated = main.columns(&ui.c);
    assert_eq!(updated[1].2, widths[1].2 + 22);
    assert_eq!(updated[2].2, widths[2].2 - 22);
    ui.c.name_width = name;
    ui.c.widths = current;
    main.drag = None;
    ui.apply(&main.selected, Some(90), Some(Action::Close));
    assert_eq!(ui.c.rules[3].action, Action::Minimize);
    assert!(ui.c.rules[1..4].iter().all(|r| r.delay == 90));
    main.drag = Some((Hit::Row(1, 0), 50, 165, 0));
    assert!(ui.drag(main, 50, 101, true));
    main.drag = None;
    assert_eq!(ui.c.rules[0].app.id, expected[1]);
    assert_eq!(ui.c.rules[3].app.id, expected[0]);
    ui.sort_rows(1);
    assert!(ui.c.rules.windows(2).all(|p| p[0].delay <= p[1].delay));
    ui.sort_rows(1);
    assert!(ui.c.rules.windows(2).all(|p| p[0].delay >= p[1].delay));
    main.drag = Some((Hit::Header(1), 215, 76, 0));
    assert!(ui.drag(main, 350, 76, true));
    assert_eq!(ui.c.order, [0, 2, 1, 3, 4]);
    ui.c.order = [0, 1, 2, 3, 4];
    main.drag = None;
    assert!(!panel.tips);
    assert_eq!(panel.hit(&ui.c, 50, FIELD_Y[6] + 10), Hit::Field(6));
    ui.click(panel, Hit::Field(6), 50, FIELD_Y[6] + 10);
    assert!(panel.tips && !ui.c.tips);
    let old_auto = panel.auto;
    assert!(!ui.click(panel, Hit::Field(3), 50, FIELD_Y[3] + 8));
    assert_ne!(old_auto, panel.auto);
    assert_eq!(ui.c.auto, old_auto);
    if !panel.auto {
        assert_eq!(panel.hit(&ui.c, 300, FIELD_Y[4] + 6), Hit::None)
    }
    panel.auto = old_auto;
    let delay = panel.delay;
    ui.click(panel, Hit::Field(5), 427, FIELD_Y[5] + 2);
    assert_eq!(panel.delay, delay + 1);
    ui.click(panel, Hit::Field(5), 427, FIELD_Y[5] + 27);
    assert_eq!(panel.delay, delay);
    panel.focus = Hit::Field(4);
    panel.begin_edit();
    assert!(!panel.edit.is_null());
    SetWindowTextW(panel.edit, wide("64").as_ptr());
    panel.end_edit();
    assert_eq!(panel.threshold, 100);
    main.begin_edit();
    assert!(!main.edit.is_null());
    let mut bounds = RECT::default();
    assert_ne!(GetWindowRect(main.edit, &mut bounds), 0);
    let mut origin = POINT::default();
    ClientToScreen(main.hnd, &mut origin);
    assert!((bounds.top + bounds.bottom - 2 * (origin.y + main.px(34))).abs() <= 1);
    SetWindowTextW(main.edit, wide("notepad").as_ptr());
    main.end_edit();
    main.update(ui);
    assert_eq!(main.rows.len(), 1);
    assert_eq!(ui.c.rules[main.rows[0]].app.name, "Notepad");
    main.query.clear();
    main.selected.clear();
    main.anchor = None;
    ui.c.rules = before;
    main.update(ui);
}

impl Ui {
    fn hint(&self, v: &View, hit: Hit) -> Hint {
        let tr = |fr, en| self.tr(fr, en);
        match hit {
            Hit::Search => Hint::new(
                tr("Filtrer les applications", "Filter apps"),
                tr(
                    "Échap pour revenir à la liste",
                    "Escape returns to the list",
                ),
                "Ctrl+F",
            ),
            Hit::Clear => Hint::new(tr("Effacer le filtre", "Clear filter"), "", ""),
            Hit::Tool(0) => Hint::new(
                tr("Ajouter des applications", "Add apps"),
                tr(
                    "Ou déposez un .exe ou un .lnk sur la liste.",
                    "Or drop an .exe or .lnk file onto the list.",
                ),
                "",
            ),
            Hit::Tool(1) => Hint::new(
                tr(
                    "Parcourir les fichiers (.exe et .lnk)",
                    "Browse files (.exe and .lnk)",
                ),
                "",
                "",
            ),
            Hit::Tool(2) => Hint::new(
                if self.paused {
                    tr("Reprendre les règles", "Resume rules")
                } else {
                    tr("Suspendre toutes les règles", "Pause all rules")
                },
                "",
                "",
            ),
            Hit::Tool(3) => Hint::new(tr("Paramètres", "Settings"), "", "Ctrl+,"),
            Hit::Header(k) => Hint::new(
                [
                    "Application",
                    tr("Délai", "Delay"),
                    "Action",
                    tr("État", "Status"),
                ][k],
                tr(
                    "Cliquer pour trier, faire glisser pour déplacer",
                    "Click to sort or drag to move",
                ),
                "",
            ),
            Hit::Resize(_) => Hint::new(tr("Ajuster la largeur", "Resize column"), "", ""),
            Hit::Row(i, _) if v.page == Page::Pick => self
                .apps
                .get(i)
                .map(|a| {
                    Hint::new(
                        &a.name,
                        if v.selected.contains(&a.id) {
                            tr("Sélectionnée", "Selected")
                        } else {
                            tr("Ajouter à la sélection", "Add to selection")
                        },
                        tr("Espace", "Space"),
                    )
                })
                .unwrap_or_default(),
            Hit::Row(i, k) => {
                let Some(r) = self.c.rules.get(i) else {
                    return Hint::default();
                };
                let name = &r.app.name;
                match k {
                    0 => Hint::new(
                        name,
                        &format!(
                            "{} - {} min - {}",
                            self.action(r.action, &r.app),
                            r.delay,
                            r.label(self.c.en)
                        ),
                        "",
                    ),
                    1 => Hint::new(
                        &format!("{} - {} min", name, r.delay),
                        tr("Modifier le délai", "Change delay"),
                        "F2",
                    ),
                    2 => Hint::new(
                        &format!("{} - {}", name, self.action(r.action, &r.app)),
                        match r.action {
                            Action::Close => tr(
                                "Demander la fermeture de la fenêtre. L’application peut demander d’enregistrer.",
                                "Request a normal window close. The app may ask you to save.",
                            ),
                            Action::Minimize => tr(
                                "Réduire dans la barre des tâches",
                                "Minimize to the taskbar",
                            ),
                            Action::Tray => tr(
                                "Réduire dans la zone de notification",
                                "Minimize to the notification area",
                            ),
                        },
                        tr("Entrée", "Enter"),
                    ),
                    3 => Hint::new(name, &r.label(self.c.en), ""),
                    _ => Hint::new(
                        &format!(
                            "{} {}",
                            tr("Retirer la règle pour", "Remove rule for"),
                            name
                        ),
                        tr("L’application reste ouverte.", "The app stays open."),
                        tr("Suppr", "Delete"),
                    ),
                }
            }
            Hit::Field(k) => {
                let check = |flag| {
                    if flag {
                        tr("Activé", "On")
                    } else {
                        tr("Désactivé", "Off")
                    }
                };
                let (name, value) = match k {
                    0 => (
                        tr("Thème", "Theme"),
                        [
                            tr("Suivre le système", "Follow system"),
                            tr("Clair", "Light"),
                            tr("Sombre", "Dark"),
                        ][self.c.theme as usize]
                            .to_owned(),
                    ),
                    1 => (
                        tr("Langue", "Language"),
                        if self.c.en { "English" } else { "Français" }.into(),
                    ),
                    2 => (
                        tr(
                            "Ouvrir Quitter à la connexion Windows",
                            "Open Quitter when I sign in to Windows",
                        ),
                        check(v.start).into(),
                    ),
                    3 => (
                        tr(
                            "Ajouter automatiquement les applications gourmandes",
                            "Automatically add apps with high memory use",
                        ),
                        check(v.auto).into(),
                    ),
                    6 => (
                        tr("Afficher les infobulles", "Show tooltips"),
                        check(v.tips).into(),
                    ),
                    4 => (
                        tr("À partir de", "Memory threshold"),
                        format!("{} {}", v.threshold, tr("Mo de RAM", "MB of RAM")),
                    ),
                    _ => (
                        tr("Délai d’inactivité par défaut", "Default idle time"),
                        format!("{} min", v.delay),
                    ),
                };
                Hint::new(name, &value, tr("Espace", "Space"))
            }
            Hit::About => Hint::new(tr("À propos", "About"), "", ""),
            Hit::Cancel => Hint::new(tr("Annuler", "Cancel"), "", tr("Échap", "Escape")),
            Hit::Accept => Hint::new(
                match v.page {
                    Page::Settings => tr("Enregistrer", "Save"),
                    Page::Pick => tr("Ajouter la sélection", "Add selected"),
                    _ => tr("Valider", "Apply"),
                },
                "",
                tr("Entrée", "Enter"),
            ),
            _ if v.page == Page::Delay => Hint::new(
                tr("Minutes d’inactivité", "Minutes of inactivity"),
                "1 - 10080",
                "",
            ),
            _ => Hint::default(),
        }
    }
    unsafe fn announce(&self, v: &mut View) {
        if self.test || !v.keyboard && GetFocus() != v.edit && GetFocus() != v.hnd {
            return;
        }
        let info = self.hint(v, v.focus);
        let handle = if v.editing { v.edit } else { v.hnd };
        if let Some(hints) = &mut v.hints {
            hints.announce(handle, info);
        }
    }
    unsafe fn show_tip(&self, v: &mut View) {
        let tooltip = if !v.tips || v.drag.is_some() || v.hot == Hit::None {
            String::new()
        } else {
            let hint = self.hint(v, v.hot);
            if matches!(v.hot, Hit::Field(_)) {
                hint.name
            } else {
                hint.text()
            }
        };
        if let Some(hints) = &mut v.hints {
            hints.hover(&tooltip)
        }
    }
    fn selected_row(&self, v: &View) -> Option<usize> {
        if let Hit::Row(i, _) = v.focus
            && v.rows.contains(&i)
            && self
                .c
                .rules
                .get(i)
                .is_some_and(|r| v.selected.contains(&r.app.id))
        {
            return Some(i);
        }
        v.rows
            .iter()
            .copied()
            .find(|&i| v.selected.contains(&self.c.rules[i].app.id))
    }
    unsafe fn edit_selected(&mut self, v: &mut View, col: usize) {
        let Some(i) = self.selected_row(v) else {
            return;
        };
        v.focus = Hit::Row(i, col);
        if let Some(n) = v.rows.iter().position(|&j| j == i) {
            let y = n as i32 * 44;
            v.scroll = v.scroll.min(y).max(y + 44 - v.bottom() + v.top());
        }
        if !self.test {
            self.choice(v, i, col)
        }
    }
}
