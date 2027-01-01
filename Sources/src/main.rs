// Quitter - cycle Win32, instance unique et préférences héritées.
// Révision : 01/01/2027. Usage : Quitter.exe [--background].
#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
mod about;
#[cfg(test)]
mod checks;
mod engine;
mod feedback;
mod icons;
mod model;
mod paint;
mod platform;
mod popup;
mod runtime;
mod ui;
use engine::{Action, State};
use model::{App, Config};
use std::{
    cell::RefCell,
    mem::size_of,
    path::PathBuf,
    ptr::{null, null_mut},
};
use ui::{Ui, View};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::{Com::*, LibraryLoader::*, Registry::*, Threading::*},
    UI::{
        Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*,
        WindowsAndMessaging::*,
    },
};
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn text(buf: &[u16]) -> String {
    String::from_utf16_lossy(buf.split(|&v| v == 0).next().unwrap_or_default())
}
fn number(key: &str, name: &str, default: u32) -> u32 {
    let mut dst = [0u16; 16];
    let mut len = 32;
    let mut ty = 0;
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_DWORD | RRF_RT_REG_SZ,
            &mut ty,
            dst.as_mut_ptr().cast(),
            &mut len,
        ) == ERROR_SUCCESS
        {
            if let Ok(value) = text(&dst).parse() {
                return value;
            }
            if ty == REG_DWORD {
                return dst[0] as u32;
            }
        }
    }
    default
}
fn system_dark() -> bool {
    number(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
        1,
    ) == 0
}
fn prefs() -> (bool, u32) {
    let key = r"Software\QuitterLocal\Quitter\appearance";
    (
        number(key, "language", 1) == 2,
        number(key, "theme", 0).min(2),
    )
}
thread_local! {static UI:RefCell<Option<Ui>>=const{RefCell::new(None)};}
const TRAY: u32 = WM_APP + 12;
const REFRESH: u32 = WM_APP + 13;
const REVEAL: u32 = WM_APP + 14;
const RUN_CMD: u32 = WM_APP + 15;

const CLASS: &str = "Quitter.Native.Panel.v3";
unsafe fn tray(h: HWND, mode: u32) -> bool {
    let mut t = NOTIFYICONDATAW::default();
    t.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    t.hWnd = h;
    t.uID = 1;
    t.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    t.uCallbackMessage = TRAY;
    t.hIcon = LoadIconW(GetModuleHandleW(null()), 1 as _);
    t.szTip[..8].copy_from_slice(&wide("Quitter"));
    Shell_NotifyIconW(mode, &t) != 0
}
unsafe fn reveal(h: HWND) {
    ShowWindow(
        h,
        if IsIconic(h) != 0 {
            SW_RESTORE
        } else {
            SW_SHOW
        },
    );
    SetForegroundWindow(h);
}
unsafe fn warning(h: HWND, s: &str) {
    MessageBoxW(
        h,
        wide(s).as_ptr(),
        wide("Quitter").as_ptr(),
        MB_OK | MB_ICONWARNING,
    );
}
unsafe extern "system" fn dispatch(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Menu messages re-enter the window procedure while Ui is borrowed.
    if matches!(m, WM_MEASUREITEM | WM_DRAWITEM) && w == 0 && l != 0 && popup::handle(m, l) {
        return 1;
    }
    if m == WM_ERASEBKGND {
        return 1;
    }
    if m == WM_DESTROY {
        return 0;
    }
    if m == WM_DPICHANGED {
        let r = &*(l as *const RECT);
        SetWindowPos(
            h,
            null_mut(),
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
        PostMessageW(h, REFRESH, 0, 0);
        return 0;
    }
    if m == WM_SIZE || m == WM_THEMECHANGED || m == WM_SETTINGCHANGE {
        PostMessageW(h, REFRESH, 0, 0);
        return 0;
    }
    if m == WM_GETMINMAXINFO {
        if GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_THICKFRAME != 0 {
            let d = GetDpiForWindow(h) as i32;
            let mut r = RECT {
                left: 0,
                top: 0,
                right: 620 * d / 96,
                bottom: 436 * d / 96,
            };
            AdjustWindowRectExForDpi(&mut r, WS_OVERLAPPEDWINDOW, 0, 0, d as u32);
            (*(l as *mut MINMAXINFO)).ptMinTrackSize = POINT {
                x: r.right - r.left,
                y: r.bottom - r.top,
            };
            return 0;
        }
    }
    if m == WM_COMMAND && w >> 16 == EN_CHANGE as usize {
        PostMessageW(h, REFRESH, 1, 0);
        return 0;
    }
    if m == WM_COMMAND && w >> 16 == EN_KILLFOCUS as usize {
        PostMessageW(h, REFRESH, 2, 0);
        return 0;
    }
    let result = UI.with(|cell| {
        cell.try_borrow_mut()
            .ok()
            .and_then(|mut slot| slot.as_mut()?.message(h, m, w, l))
    });
    result.unwrap_or_else(|| DefWindowProcW(h, m, w, l))
}
unsafe fn register() -> bool {
    let name = wide(CLASS);
    let inst = GetModuleHandleW(null());
    let c = WNDCLASSW {
        lpfnWndProc: Some(dispatch),
        hInstance: inst,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hIcon: LoadIconW(inst, 1 as _),
        lpszClassName: name.as_ptr(),
        ..Default::default()
    };
    RegisterClassW(&c) != 0 || GetLastError() == ERROR_CLASS_ALREADY_EXISTS
}
unsafe fn create(parent: HWND, title: &str, width: i32, height: i32) -> HWND {
    let style = if parent.is_null() {
        WS_OVERLAPPEDWINDOW
    } else {
        WS_CAPTION | WS_SYSMENU | WS_POPUP
    };
    let d = if parent.is_null() {
        GetDpiForSystem()
    } else {
        GetDpiForWindow(parent)
    }
    .max(96);
    let mut bounds = RECT::default();
    if parent.is_null() {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut bounds as *mut RECT).cast(), 0);
    } else {
        GetWindowRect(parent, &mut bounds);
    }
    let mut r = RECT {
        left: 0,
        top: 0,
        right: width * d as i32 / 96,
        bottom: height * d as i32 / 96,
    };
    AdjustWindowRectExForDpi(&mut r, style, 0, 0, d);
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let win = CreateWindowExW(
        0,
        wide(CLASS).as_ptr(),
        wide(title).as_ptr(),
        style | WS_CLIPCHILDREN,
        (bounds.left + bounds.right - w) / 2,
        (bounds.top + bounds.bottom - h) / 2,
        w,
        h,
        parent,
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if !win.is_null() && !parent.is_null() {
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(MonitorFromWindow(win, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 {
            let a = mi.rcWork;
            let x = ((bounds.left + bounds.right - w) / 2)
                .min(a.right - w)
                .max(a.left);
            let y = ((bounds.top + bounds.bottom - h) / 2)
                .min(a.bottom - h)
                .max(a.top);
            SetWindowPos(
                win,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    win
}
unsafe fn launch(background: bool) -> i32 {
    let event = CreateEventW(null(), 0, 0, wide(r"Local\Quitter.Qt.Nicolas.v2").as_ptr());
    if event.is_null() {
        return 2;
    }
    if GetLastError() == ERROR_ALREADY_EXISTS {
        if !background {
            SetEvent(event);
        }
        CloseHandle(event);
        return 0;
    }
    let Some(dir) = std::env::var_os("LOCALAPPDATA") else {
        return 3;
    };
    let (en, theme) = prefs();
    let Ok(config) = Config::load(
        PathBuf::from(dir).join("QuitterLocal/Quitter/regles.json"),
        en,
        theme,
    ) else {
        if !background {
            warning(
                null_mut(),
                if en {
                    "Could not read rules. The file was left unchanged."
                } else {
                    "Impossible de lire les règles. Le fichier est conservé sans modification."
                },
            );
        }
        return 3;
    };
    if !register() {
        return 4;
    }
    let mut a = RECT::default();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut a as *mut RECT).cast(), 0);
    let height = ((a.bottom - a.top) * 96 / GetDpiForSystem().max(96) as i32 - 65).clamp(436, 810);
    let h = create(null_mut(), "Quitter", 710, height);
    if h.is_null() {
        return 5;
    }
    let mut ui = Ui::new(h, config, false);
    ui.tray = tray(h, NIM_ADD);
    let visible = !background || !ui.tray;
    UI.with(|c| c.replace(Some(ui)));
    DragAcceptFiles(h, 1);
    if visible {
        reveal(h)
    }
    PostMessageW(h, REFRESH, 0, 0);
    if SetTimer(h, 1, 2000, None) == 0 || SetTimer(h, 2, 250, None) == 0 {
        return 6;
    }
    let mut msg = MSG::default();
    'run: loop {
        match MsgWaitForMultipleObjects(1, &event, 0, INFINITE, QS_ALLINPUT) {
            WAIT_OBJECT_0 => {
                PostMessageW(h, REVEAL, 0, 0);
            }
            WAIT_FAILED => break,
            _ => {}
        }
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                break 'run;
            }
            if msg.message == WM_KEYDOWN
                && UI.with(|cell| {
                    cell.borrow_mut()
                        .as_mut()
                        .is_some_and(|ui| ui.key(msg.hwnd, msg.wParam as u16))
                })
            {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    KillTimer(h, 1);
    tray(h, NIM_DELETE);
    UI.with(|c| c.replace(None));
    DestroyWindow(h);
    CloseHandle(event);
    0
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() > 1 || args.first().is_some_and(|s| s != "--background") {
        std::process::exit(64)
    }
    unsafe {
        if SetDefaultDllDirectories(
            LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        ) == 0
        {
            std::process::exit(1)
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let com = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let code = launch(!args.is_empty());
        if com >= 0 {
            CoUninitialize()
        }
        std::process::exit(code)
    }
}
