// Quitter - end-to-end Windows rule tests on a non-interactive desktop.
// Date : 01/01/2027
//
// Windows has one global input desktop. Do not switch to the private desktop
// or inject input. Query the actual active window of the chosen fixture queue
// instead. The test also controls the deadline and observes WS_VISIBLE directly,
// since the private desktop itself is hidden. No global input or focus.
use super::*;
use crate::wide;
use std::{
    cell::Cell,
    env, fs,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    System::{LibraryLoader::GetModuleHandleW, StationsAndDesktops::*},
    UI::Input::KeyboardAndMouse::{GetActiveWindow, SetActiveWindow},
};

thread_local! {pub(super) static QUEUE:Cell<u32>=const{Cell::new(0)};}
pub(super) fn queue_window(id: u32) -> HWND {
    unsafe {
        let mut info = GUITHREADINFO::default();
        info.cbSize = size_of::<GUITHREADINFO>() as u32;
        if GetGUIThreadInfo(id, &mut info) == 0 {
            return null_mut();
        }
        info.hwndActive
    }
}
fn desktop_name() -> String {
    unsafe {
        let desk = GetThreadDesktop(GetCurrentThreadId());
        let mut buf = [0u16; 128];
        let mut len = 0;
        assert_ne!(
            GetUserObjectInformationW(desk, UOI_NAME, buf.as_mut_ptr().cast(), 256, &mut len),
            0
        );
        decode(&buf)
    }
}
const PREFIX: &str = "QuitterTest_Rules_";
const FIXTURE: &str = "QuitterFixture.exe";
struct PrivateDesk {
    previous: HDESK,
    desk: HDESK,
}
impl Drop for PrivateDesk {
    fn drop(&mut self) {
        unsafe {
            QUEUE.set(0);
            SetThreadDesktop(self.previous);
            CloseDesktop(self.desk);
        }
    }
}
struct Root(PathBuf);
impl Drop for Root {
    fn drop(&mut self) {
        let file = self.0.join(FIXTURE);
        for _ in 0..50 {
            if !file.exists() || fs::remove_file(&file).is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let _ = fs::remove_dir(&self.0);
    }
}
struct Child {
    process: HANDLE,
    pid: u32,
}
impl Drop for Child {
    fn drop(&mut self) {
        unsafe {
            WaitForSingleObject(self.process, 15000);
            CloseHandle(self.process);
        }
    }
}
fn spawn_child(exe: &Path, desk: &str) -> Child {
    let mut buf = [0u16; 128];
    let mut len = 0;
    unsafe {
        assert_ne!(
            GetUserObjectInformationW(
                GetProcessWindowStation(),
                UOI_NAME,
                buf.as_mut_ptr().cast(),
                256,
                &mut len
            ),
            0
        );
    }
    let mut desktop = wide(&format!("{}\\{}", decode(&buf), desk));
    let mut cmd = wide(&format!(
        "\"{}\" --exact runtime::desktop_tests::controlled_window_fixture --ignored --test-threads=1",
        exe.display()
    ));
    let exe = wide(exe.to_str().unwrap());
    unsafe {
        let mut info = STARTUPINFOW::default();
        info.cb = size_of::<STARTUPINFOW>() as u32;
        info.lpDesktop = desktop.as_mut_ptr();
        let mut child = PROCESS_INFORMATION::default();
        let ok = CreateProcessW(
            exe.as_ptr(),
            cmd.as_mut_ptr(),
            null(),
            null(),
            0,
            CREATE_NO_WINDOW,
            null(),
            null(),
            &info,
            &mut child,
        );
        assert_ne!(ok, 0, "fixture startup failed: {}", GetLastError());
        CloseHandle(child.hThread);
        Child {
            process: child.hProcess,
            pid: child.dwProcessId,
        }
    }
}
unsafe extern "system" fn window_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_CLOSE {
            PostQuitMessage(42);
        }
        DefWindowProcW(h, msg, w, l)
    }
}
fn create_window(title: &str) -> HWND {
    unsafe {
        assert!(desktop_name().starts_with(PREFIX));
        let class = wide("QuitterRuleFixture");
        let inst = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: inst,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let h = CreateWindowExW(
            0,
            class.as_ptr(),
            wide(title).as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            40,
            40,
            320,
            180,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        assert!(!h.is_null());
        ShowWindow(h, SW_SHOWNOACTIVATE);
        SetActiveWindow(h);
        assert_eq!(GetActiveWindow(), h);
        h
    }
}
#[test]
#[ignore = "Fixture child process only. The desktop rule test starts it automatically."]
fn controlled_window_fixture() {
    let exe = env::current_exe().unwrap();
    if exe.file_name().unwrap() != FIXTURE {
        return;
    }
    let desk = desktop_name();
    assert!(desk.starts_with(PREFIX));
    assert_eq!(
        exe.parent().unwrap().file_name().unwrap().to_str().unwrap(),
        desk
    );
    let h = create_window(&desk);
    assert_ne!(
        unsafe { GetWindowLongPtrW(h, GWL_STYLE) } as u32 & WS_VISIBLE,
        0
    );
    unsafe {
        let mut msg = MSG::default();
        assert_ne!(SetTimer(h, 1, 12000, None), 0);
        loop {
            let read = GetMessageW(&mut msg, null_mut(), 0, 0);
            assert!(read >= 0);
            if read == 0 {
                assert_eq!(msg.wParam, 42);
                break;
            }
            if msg.message == WM_TIMER {
                DestroyWindow(h);
                panic!("fixture timeout")
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        assert_eq!(IsWindow(h), 0);
    }
}
#[track_caller]
fn wait_for(mut condition: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(5);
    while !condition() {
        assert!(Instant::now() < until, "window condition timed out");
        thread::sleep(Duration::from_millis(15));
    }
}
fn submit(rt: &mut Runtime, config: &mut Config, w: HWND, pid: u32, paused: bool) -> State {
    assert!(desktop_name().starts_with(PREFIX));
    assert_eq!(pid_for(w), pid);
    let catalog = rt.catalog.clone();
    let list = windows(&catalog).unwrap();
    assert_eq!(list.len(), 1, "unexpected desktop inventory");
    assert_eq!(list[0].handle, w as usize);
    assert_eq!(list[0].pid, pid);
    let active = foreground(&catalog);
    assert!(active.is_some());
    let at = Instant::now();
    let (tx, rx) = mpsc::channel();
    tx.send(Some(Snapshot {
        at,
        windows: list,
        active,
        usage: None,
        catalog,
    }))
    .unwrap();
    rt.scan = Some(rx);
    assert!(!rt.poll(config, paused));
    config.rules[0].state
}
fn scenario(desk: &str, root: &Path) {
    unsafe {
        let previous = GetThreadDesktop(GetCurrentThreadId());
        let private = CreateDesktopW(wide(desk).as_ptr(), null(), null(), 0, GENERIC_ALL, null());
        assert!(!private.is_null() && private != previous);
        let _desk = PrivateDesk {
            previous,
            desk: private,
        };
        assert_ne!(SetThreadDesktop(private), 0);
        assert_eq!(desktop_name(), desk);
        let control = create_window("Controller");
        let parent = GetCurrentThreadId();
        let fixture = root.join(FIXTURE);
        let child = spawn_child(&fixture, desk);
        let mut h = null_mut();
        wait_for(|| {
            unsafe extern "system" fn find(hwnd: HWND, data: LPARAM) -> i32 {
                let args = unsafe { &mut *(data as *mut (u32, HWND)) };
                // EnumDesktopWindows can see a window before creation and activation finish.
                if pid_for(hwnd) == args.0
                    && GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_VISIBLE != 0
                    && queue_window(GetWindowThreadProcessId(hwnd, null_mut())) == hwnd
                {
                    args.1 = hwnd
                }
                1
            }
            let mut args = (child.pid, null_mut::<std::ffi::c_void>());
            assert_ne!(
                EnumDesktopWindows(
                    private,
                    Some(find),
                    (&mut args as *mut (u32, HWND)) as isize
                ),
                0,
                "enum failed {}",
                GetLastError()
            );
            h = args.1;
            if WaitForSingleObject(child.process, 0) == 0 {
                let mut status = 0;
                GetExitCodeProcess(child.process, &mut status);
                panic!("fixture exited: {status}")
            }
            !h.is_null()
        });
        let target = GetWindowThreadProcessId(h, null_mut());
        assert_ne!(target, 0);
        assert_ne!(GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_VISIBLE, 0);
        QUEUE.set(target);
        assert_eq!(
            queue_window(target),
            h,
            "queue selection failed {}",
            GetLastError()
        );
        let mut c = Config::load(root.join("absent.json"), false, 0).unwrap();
        c.auto = false;
        let mut rt = Runtime {
            start: Some(Instant::now() - Duration::from_secs(240)),
            last: Some(Instant::now()),
            ..Default::default()
        };
        let w = inspect(h, &rt.catalog).expect("fixture visibility");
        assert!(!w.protected && !w.minimized);
        c.rules.push(Rule::new(w.app.clone(), 1));
        QUEUE.set(target);
        assert_eq!(submit(&mut rt, &mut c, h, child.pid, false), State::Active);
        c.rules[0].timer.reset(0);
        assert_eq!(submit(&mut rt, &mut c, h, child.pid, false), State::Active);
        assert!(!change(&w, Action::Close, &rt.catalog));
        assert_ne!(IsWindow(h), 0);
        QUEUE.set(parent);
        assert_eq!(queue_window(parent), control);
        c.rules[0].timer.reset(0);
        assert_eq!(submit(&mut rt, &mut c, h, child.pid, true), State::Paused);
        assert!(rt.scan.is_none());
        assert_eq!(IsIconic(h), 0);
        assert!(!rt.poll(&mut c, false));
        assert_eq!(
            submit(&mut rt, &mut c, h, child.pid, false),
            State::Protected
        );
        assert_eq!(submit(&mut rt, &mut c, h, child.pid, false), State::Waiting);
        assert_eq!(IsIconic(h), 0);
        c.rules[0].timer.reset(0);
        assert_eq!(submit(&mut rt, &mut c, h, child.pid, false), State::Sent);
        wait_for(|| IsIconic(h) != 0);
        assert_eq!(
            submit(&mut rt, &mut c, h, child.pid, false),
            State::Minimized
        );
        assert_eq!(pid_for(h), child.pid);
        assert_ne!(ShowWindowAsync(h, SW_SHOWNOACTIVATE), 0);
        wait_for(|| IsIconic(h) == 0);
        c.rules[0].action = Action::Close;
        assert_eq!(submit(&mut rt, &mut c, h, child.pid, false), State::Waiting);
        c.rules[0].timer.reset(0);
        assert_eq!(submit(&mut rt, &mut c, h, child.pid, false), State::Sent);
        assert_eq!(WaitForSingleObject(child.process, 5000), WAIT_OBJECT_0);
        let mut code = 0;
        assert_ne!(GetExitCodeProcess(child.process, &mut code), 0);
        assert_eq!(code, 0);
        assert_eq!(IsWindow(h), 0);
        assert_eq!(queue_window(parent), control);
        DestroyWindow(control);
        UnregisterClassW(
            wide("QuitterRuleFixture").as_ptr(),
            GetModuleHandleW(null()),
        );
    }
}
#[test]
fn private_desktop_rule_actions() {
    let id = format!(
        "{PREFIX}{}_{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let dir = env::temp_dir().join(&id);
    fs::create_dir(&dir).unwrap();
    let guard = Root(dir.clone());
    fs::copy(env::current_exe().unwrap(), dir.join(FIXTURE)).unwrap();
    let root = dir.clone();
    let result = thread::spawn(move || scenario(&id, &root)).join();
    drop(guard);
    assert!(!dir.exists());
    if let Err(e) = result {
        std::panic::resume_unwind(e)
    }
}
#[test]
#[ignore = "Read-only compatibility check requires explicit QUITTER_VERIFY_CURRENT_RULES=1."]
fn opt_in_read_only_legacy_profile() {
    assert!(
        env::var("QUITTER_VERIFY_CURRENT_RULES").as_deref() == Ok("1"),
        "Opt-in required"
    );
    let path = PathBuf::from(env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA unavailable"))
        .join("QuitterLocal/Quitter/regles.json");
    let before = fs::read(&path).expect("read-only profile unavailable");
    let raw: serde_json::Value = serde_json::from_slice(&before).expect("invalid JSON");
    let c = Config::load(path.clone(), false, 0).expect("migration failed");
    let old = raw["regles"].as_array().unwrap();
    let retained = old.iter().filter(|v| v["action"] != 3).count();
    assert_eq!(c.rules.len(), retained);
    let mut changes = 0;
    for v in old {
        let id = v["id"].as_str().unwrap();
        if v["action"] == 3 {
            assert!(c.exclude.contains(id));
            continue;
        }
        let r = c
            .rules
            .iter()
            .find(|r| r.app.id == id)
            .expect("missing rule");
        assert!(r.app == App::from(v));
        assert!(r.delay as u64 == v["minutes"].as_u64().unwrap_or(6).clamp(1, 10080));
        if r.action as u64 != v["action"].as_u64().unwrap_or(0) {
            changes += 1
        }
    }
    assert!(c.auto == raw["auto"].as_bool().unwrap_or(true));
    assert!(c.threshold == raw["seuil"].as_u64().unwrap_or(500).clamp(100, 65536));
    assert!(c.delay as u64 == raw["delai"].as_u64().unwrap_or(10).clamp(1, 10080));
    assert!(
        raw["exclusions"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|e| c.exclude.contains(e.as_str().unwrap()))
    );
    assert!(fs::read(path).unwrap() == before);
    println!(
        "Read only: rules={}, exclusions={}, action migrations={}, unchanged bytes.",
        c.rules.len(),
        c.exclude.len(),
        changes
    );
}
