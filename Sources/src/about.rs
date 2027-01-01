// Quitter - dialogue À propos Win32, technologies, auteur local et contact facultatif.
// Révision 01/01/2027. Usage interne : about::show(parent, english, dark).
use super::*;
use paint::{font, palette, rgb};
use windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows_sys::core::w;
const CONTACT: usize = 102;
struct About {
    english: bool,
    dark: bool,
    name: String,
    email: Option<String>,
}
fn authorship(name: &str) -> String {
    unsafe {
        let mut value = [0u16; 512];
        let mut len = 1024u32;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            wide(r"Software\QuitterLocal\Quitter").as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            value.as_mut_ptr().cast(),
            &mut len,
        ) == ERROR_SUCCESS
        {
            text(&value)
        } else {
            String::new()
        }
    }
}
fn valid_mail(s: &str) -> bool {
    let Some((user, domain)) = s.split_once('@') else {
        return false;
    };
    !user.is_empty()
        && user
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._%+-".contains(&c))
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
        && domain
            .rsplit_once('.')
            .is_some_and(|(_, t)| t.len() >= 2 && t.bytes().all(|c| c.is_ascii_alphabetic()))
}
impl About {
    fn tr<'a>(&self, fr: &'a str, en: &'a str) -> &'a str {
        if self.english { en } else { fr }
    }
    fn height(&self) -> i32 {
        if self.email.is_some() { 522 } else { 500 }
    }
}
fn scale(x: i32, d: i32) -> i32 {
    (x * d + 48) / 96
}
fn rect(x: i32, y: i32, w: i32, h: i32, d: i32) -> RECT {
    RECT {
        left: scale(x, d),
        top: scale(y, d),
        right: scale(x + w, d),
        bottom: scale(y + h, d),
    }
}
unsafe fn label(dc: HDC, d: i32, mut r: RECT, s: &str, sz: i32, bold: bool, c: u32, align: u32) {
    let f = font(d, sz, bold, false);
    let old = SelectObject(dc, f);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, rgb(c));
    DrawTextW(
        dc,
        wide(s).as_ptr(),
        -1,
        &mut r,
        DT_SINGLELINE | DT_NOPREFIX | DT_VCENTER | DT_END_ELLIPSIS | align,
    );
    SelectObject(dc, old);
    DeleteObject(f);
}
unsafe fn tile(dc: HDC, r: RECT, d: i32, fill: u32, outline: u32, radius: i32) {
    let pen = CreatePen(PS_SOLID, scale(1, d), rgb(outline));
    let b = CreateSolidBrush(rgb(fill));
    let op = SelectObject(dc, pen);
    let ob = SelectObject(dc, b);
    RoundRect(
        dc,
        r.left,
        r.top,
        r.right,
        r.bottom,
        scale(radius * 2, d),
        scale(radius * 2, d),
    );
    SelectObject(dc, ob);
    SelectObject(dc, op);
    DeleteObject(b);
    DeleteObject(pen);
}
unsafe fn draw(dc: HDC, d: i32, a: &About) {
    let p = palette(a.dark);
    let b = CreateSolidBrush(rgb(p.bg));
    FillRect(dc, &rect(0, 0, 406, a.height(), d), b);
    DeleteObject(b);
    let n = scale(72, d);
    let icon = LoadImageW(
        GetModuleHandleW(null()),
        1 as _,
        IMAGE_ICON,
        n,
        n,
        LR_DEFAULTCOLOR,
    );
    if !icon.is_null() {
        DrawIconEx(
            dc,
            scale(167, d),
            scale(24, d),
            icon,
            n,
            n,
            0,
            null_mut(),
            DI_NORMAL,
        );
        DestroyIcon(icon);
    }
    label(
        dc,
        d,
        rect(28, 106, 350, 36, d),
        "Quitter",
        26,
        true,
        p.fg,
        DT_CENTER,
    );
    let version = format!(
        "Version {}   -   {}",
        env!("CARGO_PKG_VERSION"),
        a.tr("Windows 64 bits", "64-bit Windows")
    );
    label(
        dc,
        d,
        rect(28, 151, 350, 18, d),
        &version,
        13,
        false,
        p.fg,
        DT_CENTER,
    );
    tile(dc, rect(28, 184, 350, 176, d), d, p.surface, p.edge, 8);
    label(
        dc,
        d,
        rect(45, 197, 316, 18, d),
        "Technologies",
        13,
        true,
        p.fg,
        DT_LEFT,
    );
    for (i, (k, v)) in [
        ("Interface", "Win32"),
        (a.tr("Langage", "Language"), "Rust 2024"),
        (a.tr("Compilateur", "Compiler"), "rustc"),
        (a.tr("Construction", "Build"), "Cargo - UCRT64"),
        (a.tr("Licence du code", "Code license"), "GNU GPL v3"),
    ]
    .iter()
    .enumerate()
    {
        let y = 223 + i as i32 * 26;
        label(dc, d, rect(45, y, 133, 18, d), k, 12, false, p.sub, DT_LEFT);
        label(
            dc,
            d,
            rect(181, y, 180, 18, d),
            v,
            13,
            false,
            p.fg,
            DT_RIGHT,
        );
    }
    tile(
        dc,
        rect(28, 370, 350, a.height() - 436, d),
        d,
        p.surface,
        p.edge,
        8,
    );
    label(
        dc,
        d,
        rect(45, 383, 316, 18, d),
        a.tr("Auteur", "Author"),
        13,
        true,
        p.fg,
        DT_LEFT,
    );
    label(
        dc,
        d,
        rect(45, 405, 316, 18, d),
        &a.name,
        13,
        false,
        p.fg,
        DT_LEFT,
    );
}
unsafe fn position(h: HWND, a: &About, d: i32, anchor: Option<RECT>) {
    let mut size = rect(0, 0, 406, a.height(), d);
    AdjustWindowRectExForDpi(
        &mut size,
        GetWindowLongW(h, GWL_STYLE) as u32,
        0,
        GetWindowLongW(h, GWL_EXSTYLE) as u32,
        d as u32,
    );
    let (w, t) = (size.right - size.left, size.bottom - size.top);
    let parent = GetParent(h);
    let mut base = RECT::default();
    GetWindowRect(parent, &mut base);
    let mut m = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m);
    let l = m.rcWork;
    let (x, y) = anchor.map(|r| (r.left, r.top)).unwrap_or((
        (base.left + base.right - w) / 2,
        (base.top + base.bottom - t) / 2,
    ));
    SetWindowPos(
        h,
        null_mut(),
        x.clamp(l.left, (l.right - w).max(l.left)),
        y.clamp(l.top, (l.bottom - t).max(l.top)),
        w,
        t,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    let width = if a.english { 61 } else { 67 };
    for (id, x, y, cx, cy) in [
        (IDOK, 378 - width, a.height() - 56, width, 32),
        (CONTACT as i32, 45, 427, 316, 18),
    ] {
        let child = GetDlgItem(h, id);
        if !child.is_null() {
            MoveWindow(
                child,
                scale(x, d),
                scale(y, d),
                scale(cx, d),
                scale(cy, d),
                1,
            );
        }
    }
    InvalidateRect(h, null(), 1);
}
unsafe extern "system" fn dialog(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == WM_INITDIALOG {
        SetWindowLongPtrW(h, GWLP_USERDATA, lp);
    }
    let ptr = GetWindowLongPtrW(h, GWLP_USERDATA) as *const About;
    if ptr.is_null() {
        return 0;
    }
    let a = &*ptr;
    let d = GetDpiForWindow(h).max(96) as i32;
    let p = palette(a.dark);
    match msg {
        WM_INITDIALOG => {
            SetWindowTextW(
                h,
                wide(a.tr("À propos de Quitter", "About Quitter")).as_ptr(),
            );
            let dark = a.dark as i32;
            DwmSetWindowAttribute(
                h,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&dark as *const i32).cast(),
                4,
            );
            let add = |id: usize, title: &str| {
                CreateWindowExW(
                    0,
                    w!("BUTTON"),
                    wide(title).as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW as u32,
                    0,
                    0,
                    1,
                    1,
                    h,
                    id as HMENU,
                    GetModuleHandleW(null()),
                    null(),
                )
            };
            let close = add(IDOK as _, a.tr("Fermer", "Close"));
            if let Some(mail) = a.email.as_ref() {
                add(CONTACT, mail);
            }
            position(h, a, d, None);
            SetFocus(close);
            return 0;
        }
        WM_ERASEBKGND => {}
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            draw(dc, d, a);
            EndPaint(h, &ps);
        }
        WM_DRAWITEM => {
            let item = &*(lp as *const DRAWITEMSTRUCT);
            let r = item.rcItem;
            let dc = item.hDC;
            if wp == CONTACT {
                let b = CreateSolidBrush(rgb(p.surface));
                FillRect(dc, &r, b);
                DeleteObject(b);
                label(
                    dc,
                    d,
                    r,
                    a.email.as_deref().unwrap_or_default(),
                    13,
                    false,
                    p.blue,
                    DT_LEFT,
                );
                if item.itemState & 16 != 0 {
                    DrawFocusRect(dc, &r);
                }
            } else {
                tile(
                    dc,
                    r,
                    d,
                    p.accent,
                    if item.itemState & 1 != 0 {
                        p.fg
                    } else {
                        p.accent
                    },
                    4,
                );
                label(
                    dc,
                    d,
                    r,
                    a.tr("Fermer", "Close"),
                    13,
                    false,
                    p.inverse,
                    DT_CENTER,
                );
            }
        }
        WM_DPICHANGED => position(h, a, (wp & 0xffff) as i32, Some(*(lp as *const RECT))),
        WM_COMMAND => match wp & 0xffff {
            CONTACT => {
                if let Some(mail) = &a.email {
                    let addr = format!("mailto:{}", mail.replace('%', "%25"));
                    ShellExecuteW(
                        h,
                        w!("open"),
                        wide(&addr).as_ptr(),
                        null(),
                        null(),
                        SW_SHOWNORMAL,
                    );
                }
            }
            1 | 2 => {
                EndDialog(h, 0);
            }
            _ => return 0,
        },
        WM_CLOSE => {
            EndDialog(h, 0);
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            return 0;
        }
        _ => return 0,
    }
    1
}
fn template() -> [u32; 6] {
    let mut layout = [0u32; 6];
    layout[0] = WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN | DS_MODALFRAME as u32;
    layout
}
pub unsafe fn show(h: HWND, en: bool, dark: bool) {
    let name = authorship("nom");
    let mail = authorship("mail");
    let a = About {
        english: en,
        dark,
        name: if name.trim().is_empty() {
            "Nicolas Richard".into()
        } else {
            name
        },
        email: valid_mail(&mail).then_some(mail),
    };
    // DLGTEMPLATE aligned on a DWORD, no menu, default class and empty caption.
    let template = template();
    DialogBoxIndirectParamW(
        GetModuleHandleW(null()),
        template.as_ptr().cast(),
        h,
        Some(dialog),
        (&a as *const About) as isize,
    );
}
#[test]
fn mail_link() {
    assert!(valid_mail("contact+test@example.org"));
    for s in [
        "a@b",
        "x@example.org?cc=bad",
        "mailto:a@b.com",
        "a@b.com\r\nX",
    ] {
        assert!(!valid_mail(s))
    }
}

#[test]
fn private_dialog() {
    use windows_sys::Win32::System::StationsAndDesktops::*;
    std::thread::spawn(|| unsafe {
        let previous = GetThreadDesktop(GetCurrentThreadId());
        let name = wide(&format!("QuitterAbout_{}", std::process::id()));
        let desk = CreateDesktopW(name.as_ptr(), null(), null(), 0, GENERIC_ALL, null());
        assert!(!desk.is_null() && desk != previous && !previous.is_null());
        assert_ne!(SetThreadDesktop(desk), 0);
        let layout = template();
        for english in [true, false] {
            for dark in [true, false] {
                let a = About {
                    english,
                    dark,
                    name: "Nicolas Richard".into(),
                    email: english.then(|| "contact@example.org".into()),
                };
                let h = CreateDialogIndirectParamW(
                    GetModuleHandleW(null()),
                    layout.as_ptr().cast(),
                    null_mut(),
                    Some(dialog),
                    (&a as *const About) as isize,
                );
                assert!(!h.is_null());
                assert!(!GetDlgItem(h, IDOK).is_null());
                assert_eq!(!GetDlgItem(h, CONTACT as i32).is_null(), english);
                let mut area = RECT::default();
                let d = GetDpiForWindow(h) as i32;
                assert_ne!(GetClientRect(h, &mut area), 0);
                assert_eq!(
                    (area.right, area.bottom),
                    (scale(406, d), scale(a.height(), d))
                );
                let dc = GetDC(h);
                let mem = CreateCompatibleDC(dc);
                let bm = CreateCompatibleBitmap(dc, area.right, area.bottom);
                let old = SelectObject(mem, bm);
                draw(mem, d, &a);
                assert_eq!(GetPixel(mem, 4, 4), rgb(palette(dark).bg));
                assert_eq!(
                    GetPixel(mem, scale(35, d), scale(220, d)),
                    rgb(palette(dark).surface)
                );
                SelectObject(mem, old);
                DeleteObject(bm);
                DeleteDC(mem);
                ReleaseDC(h, dc);
                assert_ne!(DestroyWindow(h), 0);
            }
        }
        assert_ne!(SetThreadDesktop(previous), 0);
        assert_ne!(CloseDesktop(desk), 0);
    })
    .join()
    .unwrap()
}
