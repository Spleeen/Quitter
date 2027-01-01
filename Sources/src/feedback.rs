// Quitter - bulles système et description MSAA de la commande au clavier.
// Révision : 01/01/2027. Usage : module interne de l’interface Win32.
use super::*;
use windows::Win32::{
    Foundation::HWND as AccessibleWindow,
    System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
    UI::Accessibility::{
        CAccPropServices, IAccPropServices, NotifyWinEvent, PROPID_ACC_DESCRIPTION,
        PROPID_ACC_KEYBOARDSHORTCUT, PROPID_ACC_NAME,
    },
};
use windows::core::PCWSTR;
use windows_sys::Win32::UI::Controls::{
    TOOLTIPS_CLASSW, TTDT_INITIAL, TTDT_RESHOW, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_POP,
    TTM_SETDELAYTIME, TTM_SETMAXTIPWIDTH, TTM_UPDATETIPTEXTW, TTS_ALWAYSTIP, TTS_NOPREFIX,
    TTTOOLINFOW,
};
#[derive(Default, Clone, PartialEq, Eq)]
pub struct Hint {
    pub name: String,
    pub description: String,
    pub shortcut: String,
}
impl Hint {
    pub fn new(name: &str, description: &str, shortcut: &str) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            shortcut: shortcut.into(),
        }
    }
    pub fn text(&self) -> String {
        let mut t = self.name.clone();
        if !self.shortcut.is_empty() {
            t.push_str("  (");
            t.push_str(&self.shortcut);
            t.push(')')
        }
        if !self.description.is_empty() && self.description != self.name {
            t.push('\n');
            t.push_str(&self.description)
        }
        t
    }
}
pub struct Hints {
    host: HWND,
    tip: HWND,
    buf: Vec<u16>,
    props: Option<IAccPropServices>,
    last: Option<(HWND, Hint)>,
}
impl Hints {
    pub unsafe fn new(host: HWND) -> Self {
        let tip = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            TOOLTIPS_CLASSW,
            null(),
            WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
            0,
            0,
            0,
            0,
            host,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        let props = CoCreateInstance(&CAccPropServices, None, CLSCTX_INPROC_SERVER).ok();
        let mut result = Self {
            host,
            tip,
            buf: vec![0],
            props,
            last: None,
        };
        if !tip.is_null() {
            let mut info = result.info();
            SendMessageW(
                tip,
                TTM_ADDTOOLW,
                0,
                (&mut info as *mut TTTOOLINFOW) as isize,
            );
            SendMessageW(tip, TTM_SETDELAYTIME, TTDT_INITIAL as usize, 1500);
            SendMessageW(tip, TTM_SETDELAYTIME, TTDT_RESHOW as usize, 200);
            SendMessageW(
                tip,
                TTM_SETMAXTIPWIDTH,
                0,
                360 * GetDpiForWindow(host) as isize / 96,
            );
        }
        result
    }
    fn info(&mut self) -> TTTOOLINFOW {
        TTTOOLINFOW {
            cbSize: size_of::<TTTOOLINFOW>() as u32,
            uFlags: TTF_SUBCLASS | TTF_IDISHWND,
            hwnd: self.host,
            uId: self.host as usize,
            lpszText: self.buf.as_mut_ptr(),
            ..Default::default()
        }
    }
    pub unsafe fn hover(&mut self, label: &str) {
        if self.tip.is_null() {
            return;
        }
        let next = wide(label);
        if self.buf == next {
            return;
        }
        SendMessageW(self.tip, TTM_POP, 0, 0);
        let old = std::mem::replace(&mut self.buf, next);
        let mut info = self.info();
        SendMessageW(
            self.tip,
            TTM_UPDATETIPTEXTW,
            0,
            (&mut info as *mut TTTOOLINFOW) as isize,
        );
        drop(old);
    }
    pub unsafe fn clear(&mut self) {
        if let Some((h, _)) = self.last.take()
            && let Some(p) = &self.props
            && IsWindow(h) != 0
        {
            let _ = p.ClearHwndProps(
                AccessibleWindow(h),
                OBJID_CLIENT as u32,
                0,
                &[
                    PROPID_ACC_NAME,
                    PROPID_ACC_DESCRIPTION,
                    PROPID_ACC_KEYBOARDSHORTCUT,
                ],
            );
        }
    }
    pub unsafe fn announce(&mut self, h: HWND, info: Hint) -> bool {
        if self
            .last
            .as_ref()
            .is_some_and(|(old, i)| *old == h && i == &info)
        {
            return true;
        }
        self.clear();
        let Some(props) = &self.props else {
            return false;
        };
        if info.name.is_empty() {
            return false;
        }
        let mut success = true;
        for (key, value) in [
            (PROPID_ACC_NAME, &info.name),
            (PROPID_ACC_DESCRIPTION, &info.description),
            (PROPID_ACC_KEYBOARDSHORTCUT, &info.shortcut),
        ] {
            if !value.is_empty() {
                success &= props
                    .SetHwndPropStr(
                        AccessibleWindow(h),
                        OBJID_CLIENT as u32,
                        0,
                        key,
                        PCWSTR(wide(value).as_ptr()),
                    )
                    .is_ok();
            }
        }
        self.last = Some((h, info));
        if success {
            NotifyWinEvent(
                EVENT_OBJECT_NAMECHANGE,
                AccessibleWindow(h),
                OBJID_CLIENT,
                0,
            );
            NotifyWinEvent(EVENT_OBJECT_FOCUS, AccessibleWindow(h), OBJID_CLIENT, 0);
        }
        success
    }
    #[cfg(test)]
    pub unsafe fn installed(&self) -> bool {
        !self.tip.is_null()
            && SendMessageW(
                self.tip,
                windows_sys::Win32::UI::Controls::TTM_GETTOOLCOUNT,
                0,
                0,
            ) == 1
    }
}
impl Drop for Hints {
    fn drop(&mut self) {
        unsafe {
            self.clear();
            if !self.tip.is_null() && IsWindow(self.tip) != 0 {
                DestroyWindow(self.tip);
            }
        }
    }
}
