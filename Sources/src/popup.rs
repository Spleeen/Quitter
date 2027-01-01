// Quitter - couleurs des menus Win32 et navigation native.
// Révision : 01/01/2027. Usage interne : popup::show.
use super::*;
use windows_sys::Win32::UI::Controls::{
    DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_DISABLED, ODS_GRAYED, ODS_SELECTED, ODT_MENU,
};

struct Row {
    text: Vec<u16>,
    checked: bool,
}
struct Popup {
    rows: Vec<Row>,
    palette: paint::Palette,
    font: HFONT,
    dpi: i32,
    width: u32,
}
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.font);
        }
    }
}
thread_local! { static ACTIVE: RefCell<Option<Popup>> = const { RefCell::new(None) }; }

impl Popup {
    fn px(&self, n: i32) -> i32 {
        (n * self.dpi + 48) / 96
    }
    unsafe fn draw(&self, item: &DRAWITEMSTRUCT, row: &Row) {
        let p = self.palette;
        let disabled = item.itemState & (ODS_DISABLED | ODS_GRAYED) != 0;
        let hot = !disabled && item.itemState & ODS_SELECTED != 0;
        let dc = item.hDC;
        let saved = SaveDC(dc);
        let mut r = item.rcItem;
        let brush = CreateSolidBrush(paint::rgb(if hot { p.pressed } else { p.surface }));
        FillRect(dc, &r, brush);
        DeleteObject(brush);
        SetBkMode(dc, TRANSPARENT as i32);
        SelectObject(dc, self.font);
        let flags = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
        if row.checked {
            let mut tick = wide("✓");
            let mut mark = r;
            mark.right = mark.left + self.px(28);
            SetTextColor(dc, paint::rgb(if disabled { p.sub } else { p.accent }));
            DrawTextW(dc, tick.as_mut_ptr(), -1, &mut mark, flags | DT_CENTER);
        }
        r.left += self.px(30);
        r.right -= self.px(12);
        SetTextColor(dc, paint::rgb(if disabled { p.sub } else { p.fg }));
        let mut label = row.text.clone();
        DrawTextW(dc, label.as_mut_ptr(), -1, &mut r, flags | DT_END_ELLIPSIS);
        RestoreDC(dc, saved);
    }
}
pub unsafe fn handle(msg: u32, l: LPARAM) -> bool {
    ACTIVE.with(|active| {
        let state = active.borrow();
        let Some(menu) = state.as_ref() else {
            return false;
        };
        if msg == WM_MEASUREITEM {
            let item = &mut *(l as *mut MEASUREITEMSTRUCT);
            if item.CtlType != ODT_MENU || item.itemData == 0 {
                return false;
            }
            item.itemWidth = menu.width;
            item.itemHeight = menu.px(32) as u32;
        } else {
            let item = &*(l as *const DRAWITEMSTRUCT);
            if item.CtlType != ODT_MENU || item.itemData == 0 {
                return false;
            }
            let Some(row) = menu.rows.get(item.itemData - 1) else {
                return false;
            };
            menu.draw(item, row);
            #[cfg(test)]
            PAINTED.with(|n| n.set(n.get() + 1));
        }
        true
    })
}
pub unsafe fn show(h: HWND, x: i32, y: i32, dark: bool, list: &[(u32, &str, bool, bool)]) -> u32 {
    let p = CreatePopupMenu();
    if p.is_null() {
        return 0;
    }
    let dpi = GetDpiForWindow(h).max(96) as i32;
    let mut popup = Popup {
        rows: Vec::new(),
        palette: paint::palette(dark),
        dpi,
        font: paint::font(dpi, 12, false, false),
        width: 0,
    };
    let dc = GetDC(h);
    let old = SelectObject(dc, popup.font);
    let mut width = popup.px(112);
    for &(id, s, checked, enabled) in list {
        if id == 0 {
            AppendMenuW(p, MF_SEPARATOR, 0, null());
            continue;
        }
        let mut row = Row {
            text: wide(s),
            checked,
        };
        let mut size = SIZE::default();
        GetTextExtentPoint32W(dc, row.text.as_ptr(), row.text.len() as i32 - 1, &mut size);
        width = width.max(size.cx + popup.px(48));
        // Retain the native item text and state for screen readers and keyboard navigation.
        let info = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_ID | MIIM_DATA | MIIM_STRING | MIIM_FTYPE | MIIM_STATE,
            fType: MFT_OWNERDRAW,
            wID: id,
            dwItemData: popup.rows.len() + 1,
            fState: (if checked { MFS_CHECKED } else { 0 })
                | (if enabled { 0 } else { MFS_DISABLED }),
            dwTypeData: row.text.as_mut_ptr(),
            cch: row.text.len() as u32 - 1,
            ..Default::default()
        };
        InsertMenuItemW(p, u32::MAX, 1, &info);
        popup.rows.push(row);
    }
    SelectObject(dc, old);
    ReleaseDC(h, dc);
    popup.width = width as u32;
    let brush = CreateSolidBrush(paint::rgb(popup.palette.surface));
    let info = MENUINFO {
        cbSize: size_of::<MENUINFO>() as u32,
        fMask: MIM_BACKGROUND | MIM_STYLE,
        dwStyle: MNS_NOCHECK,
        hbrBack: brush,
        ..Default::default()
    };
    SetMenuInfo(p, &info);
    let mut pt = POINT { x, y };
    ClientToScreen(h, &mut pt);
    let previous = ACTIVE.with(|state| state.replace(Some(popup)));
    let id = TrackPopupMenu(
        p,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        h,
        null(),
    ) as u32;
    ACTIVE.with(|state| state.replace(previous));
    DestroyMenu(p);
    DeleteObject(brush);
    id
}

#[cfg(test)]
thread_local! { static PAINTED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }

#[cfg(test)]
pub unsafe fn exercise_private(h: HWND) {
    unsafe extern "system" fn dismiss(h: HWND, _: u32, id: usize, _: u32) {
        KillTimer(h, id);
        EndMenu();
    }
    ShowWindow(h, SW_SHOWNOACTIVATE);
    for dark in [false, true] {
        PAINTED.with(|n| n.set(0));
        assert_ne!(SetTimer(h, 948, 250, Some(dismiss)), 0);
        let id = show(
            h,
            24,
            32,
            dark,
            &[(1, "Réduire", true, true), (2, "Fermer", false, true)],
        );
        KillTimer(h, 948);
        assert_eq!(id, 0);
        assert!(
            PAINTED.with(|n| n.get()) >= 2,
            "Menu entries were not drawn"
        );
    }
    ShowWindow(h, SW_HIDE);
}
