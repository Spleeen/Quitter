// Quitter - vérifications Win32 sans accès au bureau interactif.
// Révision : 01/01/2027. Usage : cargo test --release --locked --offline render_private
// Rendu sur quatre échelles, deux langues et deux thèmes. QUITTER_SHOTS : dossier vide facultatif, pour les bitmaps à 192 ppp.
use super::*;
use std::io::Write;
use ui::{Hit, Page};
use windows_sys::Win32::System::StationsAndDesktops::*;
unsafe fn snapshot(ui: &mut Ui, v: &View, name: &str) {
    let (w, h) = (v.px(v.w), v.px(v.h));
    let mut buf = null_mut();
    let dc = CreateCompatibleDC(null_mut());
    assert!(!dc.is_null());
    let mut info = BITMAPINFO::default();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: 40,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB,
        ..Default::default()
    };
    let bm = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut buf, null_mut(), 0);
    assert!(!bm.is_null() && !buf.is_null());
    let old = SelectObject(dc, bm);
    paint::draw(dc, v.dpi, ui, v);
    GdiFlush();
    let bytes = std::slice::from_raw_parts(buf.cast::<u8>(), (w * h * 4) as usize);
    let corner = paint::palette(ui.dark).bg;
    assert_eq!(&bytes[..3], &corner.to_le_bytes()[..3]);
    // Vérifier la présence de texte dans chaque zone attendue à chaque échelle.
    let fg = paint::palette(ui.dark).fg.to_le_bytes();
    let ink = |x: i32, y: i32, width: i32, height: i32| {
        assert!(x >= 0 && y >= 0 && x + width <= v.w && y + height <= v.h);
        let mut count = 0;
        for row in v.px(y)..v.px(y + height) {
            let from = 4 * (row * w + v.px(x)) as usize;
            let to = 4 * (row * w + v.px(x + width)) as usize;
            count += bytes[from..to]
                .chunks_exact(4)
                .filter(|pixel| pixel[..3] == fg[..3])
                .count();
        }
        assert!(
            count >= 3,
            "{name} {}dpi ({x},{y}) en={} dark={} expected text",
            v.dpi,
            ui.c.en,
            ui.dark
        );
    };
    if name == "remove-hover" {
        let start = 4 * (v.px(113) * w + v.px(574)) as usize;
        assert_eq!(&bytes[start..start + 3], &[0x30, 0x23, 0xb4]);
    } else if name == "quitter" {
        for row in 0..7 {
            ink(56, 102 + row * 44, 145, 36);
        }
    } else {
        for y in [20, 184, 256] {
            ink(22, y, 181, 30);
        }
    }
    if matches!(v.dpi, 96 | 192)
        && let Some(dir) = std::env::var_os("QUITTER_SHOTS")
    {
        let path = PathBuf::from(dir).join(format!(
            "{name}-{}-{}-{}.bmp",
            v.dpi,
            if ui.c.en { "en" } else { "fr" },
            if ui.dark { "dark" } else { "light" }
        ));
        let mut f = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(path)
            .unwrap();
        f.write_all(b"BM").unwrap();
        for n in [
            54 + bytes.len() as i32,
            0,
            54,
            40,
            w,
            -h,
            0x200001,
            0,
            bytes.len() as i32,
            7559,
            7559,
            0,
            0,
        ] {
            f.write_all(&n.to_le_bytes()).unwrap()
        }
        f.write_all(bytes).unwrap();
    }
    SelectObject(dc, old);
    DeleteObject(bm);
    DeleteDC(dc);
}
unsafe fn verify() {
    assert!(register());
    let path = std::env::temp_dir().join(format!(
        "quitter-unwritten-{}-demo.json",
        std::process::id()
    ));
    assert!(!path.exists());
    let mut c = Config::load(path.clone(), true, 1).unwrap();
    for (path, name, delay, action, state, left) in [
        (
            "C:/Windows/System32/calc.exe",
            "Calculator",
            5,
            Action::Close,
            State::Waiting,
            128,
        ),
        (
            "C:/Windows/System32/cmd.exe",
            "Command Prompt",
            20,
            Action::Minimize,
            State::Minimized,
            0,
        ),
        (
            "C:/Windows/explorer.exe",
            "File Explorer",
            10,
            Action::Minimize,
            State::Waiting,
            402,
        ),
        (
            "C:/Program Files/Google/Chrome/Application/chrome.exe",
            "Google Chrome",
            30,
            Action::Minimize,
            State::Active,
            0,
        ),
        (
            "C:/Windows/System32/notepad.exe",
            "Notepad",
            15,
            Action::Minimize,
            State::Waiting,
            505,
        ),
        (
            "C:/Windows/System32/Taskmgr.exe",
            "Task Manager",
            10,
            Action::Close,
            State::Waiting,
            196,
        ),
        (
            "C:/Windows/System32/WindowsPowerShell/v1.0/powershell.exe",
            "Windows PowerShell",
            30,
            Action::Minimize,
            State::Minimized,
            0,
        ),
    ] {
        let mut a = App::exe(path);
        a.name = name.into();
        let mut r = model::Rule::new(a, delay);
        r.action = action;
        r.state = state;
        r.left = left;
        c.rules.push(r);
    }
    let win = create(null_mut(), "Quitter", 620, 436);
    assert!(!win.is_null());
    popup::exercise_private(win);
    let settings = create(win, "Settings", 464, ui::SETTINGS_HEIGHT);
    assert!(!settings.is_null());
    let mut ui = Ui::new(win, c, true);
    let mut main = ui.views.pop().unwrap();
    main.w = 620;
    main.h = 436;
    let mut panel = View::new(settings, Page::Settings, &ui.c, true);
    panel.w = 464;
    panel.h = ui::SETTINGS_HEIGHT;
    assert_eq!(main.rows.len(), 7);
    let saved_dpi = (main.dpi, panel.dpi);
    for dpi in [96, 120, 144, 192] {
        main.dpi = dpi;
        panel.dpi = dpi;
        for english in [false, true] {
            ui.c.en = english;
            for dark in [false, true] {
                ui.dark = dark;
                ui.c.theme = if dark { 2 } else { 1 };
                snapshot(&mut ui, &main, "quitter");
                snapshot(&mut ui, &panel, "settings");
                main.hot = Hit::Row(0, 4);
                snapshot(&mut ui, &main, "remove-hover");
                main.hot = Hit::None;
            }
        }
    }
    (main.dpi, panel.dpi) = saved_dpi;
    ui::exercise(&mut ui, &mut main, &mut panel);
    assert_eq!(main.hit(&ui.c, 50, 115), Hit::Row(0, 0));
    assert_eq!(main.hit(&ui.c, 240, 115), Hit::Row(0, 1));
    assert_eq!(main.hit(&ui.c, 390, 115), Hit::Row(0, 2));
    assert_eq!(main.hit(&ui.c, 586, 34), Hit::Tool(3));
    assert_eq!(panel.hit(&ui.c, 300, ui::FIELD_Y[4] + 3), Hit::Field(4));
    main.query = "PROMpt".into();
    main.update(&ui);
    assert_eq!(main.rows, vec![1]);
    main.query.clear();
    main.update(&ui);
    main.selected.insert(ui.c.rules[3].app.id.clone());
    ui.apply(&main.selected, Some(12), Some(Action::Close));
    assert_eq!(ui.c.rules[3].action, Action::Minimize);
    assert_eq!(ui.c.rules[3].delay, 12);
    ui.views.push(main);
    ui.message(win, RUN_CMD, 2, 0);
    assert!(ui.paused);
    assert!(ui.c.rules.iter().all(|r| r.state == State::Paused));
    ui.message(win, RUN_CMD, 2, 0);
    assert!(!ui.paused);
    let pointer = ui.views[0].px(584) as isize | ((ui.views[0].px(123) as isize) << 16);
    ui.message(win, WM_MOUSEMOVE, 0, pointer);
    assert_eq!(ui.views[0].hot, Hit::Row(0, 4));
    ui.message(win, windows_sys::Win32::UI::Controls::WM_MOUSELEAVE, 0, 0);
    assert_eq!(ui.views[0].hot, Hit::None);
    ui.message(
        win,
        WM_LBUTTONDOWN,
        0,
        ui.views[0].px(584) as isize | ((ui.views[0].px(123) as isize) << 16),
    );
    ui.message(
        win,
        WM_LBUTTONUP,
        0,
        ui.views[0].px(584) as isize | ((ui.views[0].px(123) as isize) << 16),
    );
    assert_eq!(ui.c.rules.len(), 6);
    assert!(!path.exists());
    drop(ui);
    drop(panel);
    DestroyWindow(settings);
    DestroyWindow(win);
}
#[test]
fn render_private() {
    std::thread::spawn(|| unsafe {
        let old = GetThreadDesktop(GetCurrentThreadId());
        let name = wide(&format!("QuitterTest_{}", std::process::id()));
        let desk = CreateDesktopW(name.as_ptr(), null(), null(), 0, GENERIC_ALL, null());
        assert!(!desk.is_null() && !old.is_null() && desk != old);
        assert_ne!(SetThreadDesktop(desk), 0);
        let mut actual = [0u16; 80];
        let mut len = 0;
        assert_ne!(
            GetUserObjectInformationW(
                GetThreadDesktop(GetCurrentThreadId()),
                UOI_NAME,
                actual.as_mut_ptr().cast(),
                160,
                &mut len
            ),
            0
        );
        assert_eq!(text(&actual), text(&name));
        let result = std::panic::catch_unwind(|| verify());
        SetThreadDesktop(old);
        CloseDesktop(desk);
        if let Err(err) = result {
            std::panic::resume_unwind(err)
        }
    })
    .join()
    .unwrap();
}
