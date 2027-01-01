// Quitter - Windows application catalog and settings
// Date : 01/01/2027
use crate::{
    engine::{identity, web},
    model::App,
    wide,
};
use std::{
    collections::BTreeMap,
    env, fs,
    path::Path,
    ptr::{null, null_mut},
};
use windows::{
    Win32::{
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ},
        UI::Shell::{
            BHID_EnumItems, IEnumShellItems, IShellItem, IShellLinkW, SHCreateItemFromParsingName,
            SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, SLGP_RAWPATH, ShellLink,
        },
    },
    core::{Interface, PCWSTR, w},
};
use windows_sys::Win32::{
    Foundation::*,
    Storage::{FileSystem::*, Packaging::Appx::*},
    System::{
        Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize},
        Environment::ExpandEnvironmentStringsW,
        Registry::*,
    },
    UI::WindowsAndMessaging::FindWindowW,
};

pub(crate) struct Apartment(bool);
impl Apartment {
    pub fn enter() -> Self {
        Self(unsafe { CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) >= 0 })
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() }
        }
    }
}
pub(crate) fn decode(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|c| *c == 0).unwrap_or(s.len())])
}
fn normalized(p: &str) -> String {
    p.replace('\\', "/")
}
fn env_path(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .filter(|s| !s.is_empty())
        .map(|s| normalized(&s))
}
fn native(p: &str) -> Vec<u16> {
    wide(&p.replace('/', "\\"))
}
fn valid(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 3
        && b[0].is_ascii_alphabetic()
        && b[1..3] == *b":/"
        && !p[2..].contains([':', '\0'])
        && p[3..]
            .split('/')
            .all(|c| !c.is_empty() && !c.ends_with(['.', ' ']))
}
fn local(p: &str) -> bool {
    if !valid(p) {
        return false;
    }
    unsafe {
        if !matches!(GetDriveTypeW(native(&p[..3]).as_ptr()), 2 | 3 | 6) {
            return false;
        }
        for end in p
            .match_indices('/')
            .skip(1)
            .map(|(i, _)| i)
            .chain([p.len()])
        {
            let attrs = GetFileAttributesW(native(&p[..end]).as_ptr());
            if attrs == INVALID_FILE_ATTRIBUTES
                || attrs
                    & (FILE_ATTRIBUTE_DEVICE
                        | FILE_ATTRIBUTE_OFFLINE
                        | FILE_ATTRIBUTE_REPARSE_POINT)
                    != 0
            {
                return false;
            }
        }
    }
    true
}
fn read_local(p: &str) -> Option<String> {
    if !local(p) {
        return None;
    }
    let f = fs::File::open(p).ok()?;
    if f.metadata().ok()?.len() > 4 * 1024 * 1024 {
        return None;
    }
    let text = std::io::read_to_string(f).ok()?;
    Some(text.trim_start_matches('\u{feff}').to_owned())
}
fn stem(p: &str) -> &str {
    Path::new(p)
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or_default()
}
fn clean_name(name: &str, known: &[String]) -> String {
    let full = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut s = &full[..];
    while !known.iter().any(|a| a.eq_ignore_ascii_case(s)) {
        let Some((head, tail)) = s.rsplit_once(" (") else {
            break;
        };
        let Some(n) = tail.strip_suffix(')') else {
            break;
        };
        if head.is_empty()
            || n.starts_with('0')
            || !n.bytes().all(|c| c.is_ascii_digit())
            || !matches!(n.parse::<u32>(), Ok(2..=999))
        {
            break;
        }
        s = head;
    }
    s.into()
}
fn products(p: &str) -> Vec<String> {
    let mut out = Vec::new();
    if !p.to_ascii_lowercase().ends_with(".exe") || !local(p) {
        return out;
    }
    let file = native(p);
    unsafe {
        let size = GetFileVersionInfoSizeExW(FILE_VER_GET_NEUTRAL, file.as_ptr(), null_mut());
        if size == 0 || size > 4 * 1024 * 1024 {
            return out;
        }
        let mut data = vec![0u32; (size as usize).div_ceil(4)];
        let buf = data.as_mut_ptr().cast();
        if GetFileVersionInfoExW(FILE_VER_GET_NEUTRAL, file.as_ptr(), 0, size, buf) == 0 {
            return out;
        }
        let mut raw = null_mut();
        let mut count = 0;
        if VerQueryValueW(
            buf,
            wide(r"\VarFileInfo\Translation").as_ptr(),
            &mut raw,
            &mut count,
        ) == 0
            || raw.is_null()
        {
            return out;
        }
        for field in ["ProductName", "FileDescription"] {
            for i in 0..(count / 4).min(32) as usize {
                let [lang, page] = raw.cast::<[u16; 2]>().add(i).read_unaligned();
                let key = wide(&format!(r"\StringFileInfo\{lang:04x}{page:04x}\{field}"));
                let mut val = null_mut();
                let mut len = 0;
                if VerQueryValueW(buf, key.as_ptr(), &mut val, &mut len) == 0
                    || val.is_null()
                    || !(2..=257).contains(&len)
                {
                    continue;
                }
                let s = decode(std::slice::from_raw_parts(val.cast(), len as usize));
                let lower = s.to_lowercase();
                if !s.trim().is_empty()
                    && !s.contains(['/', '\\'])
                    && !lower.contains("microsoft® windows®")
                    && !lower.contains("operating system")
                {
                    out.push(s)
                }
            }
        }
    }
    out
}
fn web_id(args: &str) -> Option<String> {
    for prefix in ["--app-id=", "_crx_", "."] {
        for (idx, _) in args.match_indices(prefix) {
            let tail = &args[idx + prefix.len()..];
            if let Some(part) = tail.get(..32) {
                let id = format!("web:{part}");
                if web(&id) && !tail.as_bytes().get(32).is_some_and(u8::is_ascii_lowercase) {
                    return Some(id);
                }
            }
        }
    }
    None
}
fn expand(buf: &[u16]) -> String {
    if !buf.contains(&0) {
        return String::new();
    }
    let mut out = vec![0u16; 32768];
    let n = unsafe { ExpandEnvironmentStringsW(buf.as_ptr(), out.as_mut_ptr(), out.len() as u32) };
    if n == 0 || n as usize > out.len() {
        String::new()
    } else {
        normalized(&decode(&out))
    }
}
fn shortcut(file: &str) -> Option<App> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let persist: IPersistFile = link.cast().ok()?;
        persist
            .Load(PCWSTR(native(file).as_ptr()), STGM_READ)
            .ok()?;
        let mut path = vec![0; 32768];
        let mut args = vec![0; 32768];
        let mut icon = vec![0; 32768];
        let mut index = 0;
        link.GetPath(&mut path, null_mut(), SLGP_RAWPATH.0 as u32)
            .ok()?;
        let path = expand(&path);
        if !path.to_ascii_lowercase().ends_with(".exe")
            || !local(&path)
            || !Path::new(&path).is_file()
        {
            return None;
        }
        let mut a = App::exe(&path);
        let chrome = matches!(
            a.path.rsplit('/').next()?.to_ascii_lowercase().as_str(),
            "chrome.exe" | "chrome_proxy.exe"
        );
        if chrome {
            link.GetArguments(&mut args).ok()?;
            if let Some(id) = web_id(&decode(&args)) {
                a.id = id
            }
        }
        if web(&a.id) || !chrome || args[0] == 0 {
            a.link = file.into();
            a.name = stem(file).into()
        }
        if link.GetIconLocation(&mut icon, &mut index).is_ok() {
            let icon = expand(&icon);
            if icon.to_ascii_lowercase().ends_with(".ico") && local(&icon) {
                a.icon = icon
            }
        }
        if a.icon.is_empty() {
            a.icon = a.path.clone()
        }
        if a.name.ends_with(')') {
            let known = if web(&a.id) && a.icon.contains(&format!("/_crx_{}/", &a.id[4..])) {
                vec![stem(&a.icon).to_owned()]
            } else {
                products(&a.path)
            };
            a.name = clean_name(&a.name, &known)
        }
        Some(a)
    }
}
pub fn resolve(path: &str) -> Option<App> {
    let p = normalized(path);
    if !local(&p) || !Path::new(&p).is_file() {
        return None;
    }
    let lower = p.to_ascii_lowercase();
    if lower.ends_with(".exe") {
        let mut a = App::exe(&p);
        if !matches!(a.id.as_str(), "steam" | "epic" | "iobit")
            && a.name.eq_ignore_ascii_case(stem(&p))
        {
            if let Some(n) = products(&p).first() {
                a.name = n.clone()
            }
        }
        return Some(a);
    }
    if !lower.ends_with(".lnk") {
        return None;
    }
    let _com = Apartment::enter();
    shortcut(&p)
}
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPS: &str = r"Software\Microsoft\Windows\CurrentVersion\App Paths";
fn reg_string(h: HKEY, key: &str, name: Option<&str>) -> Option<String> {
    let mut buf = vec![0u16; 32768];
    let mut bytes = buf.len() as u32 * 2;
    let name = name.map(wide);
    let result = unsafe {
        RegGetValueW(
            h,
            wide(key).as_ptr(),
            name.as_ref().map_or(null(), |n| n.as_ptr()),
            RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    (result == ERROR_SUCCESS).then(|| decode(&buf))
}
pub fn startup() -> bool {
    reg_string(HKEY_CURRENT_USER, RUN, Some("Quitter")).is_some_and(|s| {
        let s = s.to_ascii_lowercase();
        s.contains("quitter.exe") || s.contains("quitterquick.exe")
    })
}
pub fn set_startup(enabled: bool) -> bool {
    let key = wide(RUN);
    let name = wide("Quitter");
    unsafe {
        if enabled {
            let Ok(path) = env::current_exe() else {
                return false;
            };
            let Some(path) = path.to_str() else {
                return false;
            };
            let cmd = wide(&format!("\"{path}\" --background"));
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            ) == 0
                && reg_string(HKEY_CURRENT_USER, RUN, Some("Quitter")) == Some(decode(&cmd))
        } else {
            matches!(
                RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()),
                ERROR_SUCCESS | ERROR_FILE_NOT_FOUND
            ) && !startup()
        }
    }
}
fn terminal_tray(json: &str) -> bool {
    let mut s = String::new();
    let mut text = false;
    let mut it = json.chars().peekable();
    while let Some(c) = it.next() {
        if text && c == '\\' {
            s.push(c);
            if let Some(n) = it.next() {
                s.push(n)
            }
            continue;
        }
        if c == '"' {
            text = !text
        }
        if !text && c == '/' {
            match it.peek() {
                Some('/') => {
                    for n in it.by_ref() {
                        if n == '\n' {
                            break;
                        }
                    }
                    s.push('\n');
                    continue;
                }
                Some('*') => {
                    it.next();
                    loop {
                        match it.next() {
                            None => return false,
                            Some('*') if it.peek() == Some(&'/') => {
                                it.next();
                                break;
                            }
                            _ => {}
                        }
                    }
                    s.push(' ');
                    continue;
                }
                _ => {}
            }
        }
        s.push(c)
    }
    serde_json::from_str::<serde_json::Value>(&s)
        .is_ok_and(|v| v["minimizeToNotificationArea"] == true)
}
fn torrent_tray(ini: &str) -> bool {
    let mut section = "";
    let mut mini = false;
    let mut tray = true;
    for line in ini.lines().map(str::trim) {
        if let Some(s) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = s;
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = format!("{section}/{}", normalized(k.trim()));
            match &key[..] {
                "Preferences/General/MinimizeToTray" => mini = v.trim() == "true",
                "Preferences/General/SystrayEnabled" => tray = v.trim() == "true",
                _ => {}
            }
        }
    }
    mini && tray
}
pub fn tray_supported(a: &App) -> bool {
    if a.id.is_empty() || a.id != identity(&a.path) {
        return false;
    }
    let supported = match a.id.as_str() {
        "package:microsoft.windowsterminal:windowsterminal.exe"
        | "package:microsoft.windowsterminalpreview:windowsterminal.exe" => {
            let Some(dir) = env_path("LOCALAPPDATA") else {
                return false;
            };
            read_local(&format!(
                "{dir}/Packages/{}_8wekyb3d8bbwe/LocalState/settings.json",
                a.id.split(':').nth(1).unwrap()
            ))
            .is_some_and(|s| terminal_tray(&s))
        }
        k if k.ends_with("/qbittorrent.exe") => {
            let Some(dir) = env_path("APPDATA") else {
                return false;
            };
            if !local(&a.path)
                || Path::new(&a.path)
                    .with_file_name("profile")
                    .try_exists()
                    .unwrap_or(true)
            {
                return false;
            }
            read_local(&format!("{dir}/qBittorrent/qBittorrent.ini"))
                .is_some_and(|s| torrent_tray(&s))
        }
        _ => false,
    };
    supported && !unsafe { FindWindowW(wide("Shell_TrayWnd").as_ptr(), null()) }.is_null()
}

fn registry_paths() -> Vec<String> {
    let mut paths = Vec::new();
    unsafe {
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
                let mut key = null_mut();
                if RegOpenKeyExW(hive, wide(APPS).as_ptr(), 0, KEY_READ | view, &mut key) != 0 {
                    continue;
                }
                let mut buf = [0u16; 512];
                for i in 0..65536 {
                    let mut n = buf.len() as u32;
                    if RegEnumKeyExW(
                        key,
                        i,
                        buf.as_mut_ptr(),
                        &mut n,
                        null_mut(),
                        null_mut(),
                        null_mut(),
                        null_mut(),
                    ) != 0
                    {
                        break;
                    }
                    if let Some(p) = reg_string(key, &decode(&buf[..n as usize]), None) {
                        paths.push(normalized(p.trim().trim_matches('"')))
                    }
                }
                RegCloseKey(key);
            }
        }
    }
    paths
}
fn package_names(family: &str) -> Option<Vec<String>> {
    unsafe {
        let family = wide(family);
        let (mut n, mut len) = (0, 0);
        let err =
            GetPackagesByPackageFamily(family.as_ptr(), &mut n, null_mut(), &mut len, null_mut());
        if err == ERROR_SUCCESS && n == 0 {
            return Some(Vec::new());
        }
        if err != ERROR_INSUFFICIENT_BUFFER || n > 2048 || len > 1024 * 1024 {
            return None;
        }
        let mut ptrs = vec![null_mut(); n as usize];
        let mut buf = vec![0u16; len as usize];
        if GetPackagesByPackageFamily(
            family.as_ptr(),
            &mut n,
            ptrs.as_mut_ptr(),
            &mut len,
            buf.as_mut_ptr(),
        ) != 0
        {
            return None;
        }
        ptrs.into_iter()
            .take(n as usize)
            .map(|p| PCWSTR(p).to_string().ok())
            .collect()
    }
}
fn manifest_exe(text: &str, app: &str) -> Option<String> {
    use windows::Data::Xml::Dom::XmlDocument;
    let doc = XmlDocument::new().ok()?;
    doc.LoadXml(&text.into()).ok()?;
    let items = doc.GetElementsByTagName(&"Application".into()).ok()?;
    for i in 0..items.Length().ok()? {
        let attributes = items.Item(i).ok()?.Attributes().ok()?;
        let value = |k: &str| {
            attributes
                .GetNamedItem(&k.into())
                .ok()?
                .InnerText()
                .ok()
                .map(|s| s.to_string())
        };
        if value("Id").as_deref() != Some(app) {
            continue;
        }
        let rel = normalized(&value("Executable")?);
        if !rel.to_ascii_lowercase().ends_with(".exe")
            || rel.contains(':')
            || rel.starts_with('/')
            || rel
                .split('/')
                .any(|p| p.is_empty() || p == ".." || p == ".")
        {
            return None;
        }
        return Some(rel);
    }
    None
}
fn package_exe(id: &str) -> Option<String> {
    let (family, app) = id.split_once('!')?;
    if id.contains(['\\', '/']) {
        return None;
    }
    for package in package_names(family)? {
        let mut root = vec![0u16; 4096];
        let mut n = root.len() as u32;
        if unsafe { GetPackagePathByFullName(wide(&package).as_ptr(), &mut n, root.as_mut_ptr()) }
            != 0
        {
            continue;
        }
        let root = normalized(&decode(&root));
        if !root.to_ascii_lowercase().contains("/windowsapps/") {
            continue;
        }
        let Some(text) = read_local(&format!("{root}/AppxManifest.xml")) else {
            continue;
        };
        if let Some(exe) = manifest_exe(&text, app) {
            let p = format!("{root}/{exe}");
            if local(&p) && Path::new(&p).is_file() {
                return Some(p);
            }
        }
    }
    None
}
fn shell_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let raw = item.GetDisplayName(kind).ok()?;
        if raw.is_null() {
            return None;
        }
        let s = raw.to_string().ok();
        CoTaskMemFree(raw.0.cast());
        s
    }
}
fn store_programs() -> Option<Vec<App>> {
    unsafe {
        let folder: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None).ok()?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems).ok()?;
        let mut out = Vec::new();
        loop {
            let mut next = [None];
            if items.Next(&mut next, None).is_err() {
                break;
            }
            let Some(item) = next[0].take() else { break };
            let Some(path) =
                shell_name(&item, SIGDN_PARENTRELATIVEPARSING).and_then(|id| package_exe(&id))
            else {
                continue;
            };
            let Some(title) = shell_name(&item, SIGDN_NORMALDISPLAY) else {
                continue;
            };
            let mut app = App::exe(&path);
            app.name = title;
            out.push(app);
        }
        Some(out)
    }
}
fn links(dir: &str, depth: usize, paths: &mut Vec<String>) {
    if !local(dir) {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = normalized(&e.path().to_string_lossy());
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() && depth > 0 {
            links(&p, depth - 1, paths)
        } else if t.is_file() && p.to_ascii_lowercase().ends_with(".lnk") {
            paths.push(p)
        }
    }
}
fn skip(p: &str) -> bool {
    let s = p.rsplit('/').next().unwrap_or("").to_lowercase();
    !s.contains("iobit")
        && [
            "unins",
            "désinstall",
            "remove ",
            "installer",
            "readme",
            "manual",
            "help.",
            "update.exe",
            "maintenancetool",
            "setup.exe",
            "repair",
            "license",
            "licence",
            "command prompt",
        ]
        .iter()
        .any(|k| s.contains(k))
}
fn installed(a: &App) -> bool {
    let exe = a.path.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
    !skip(&a.path)
        && !matches!(
            &exe[..],
            "cmd.exe"
                | "powershell.exe"
                | "pwsh.exe"
                | "wscript.exe"
                | "cscript.exe"
                | "rundll32.exe"
                | "msiexec.exe"
                | "mshta.exe"
                | "control.exe"
                | "conhost.exe"
                | "mmc.exe"
                | "explorer.exe"
                | "dllhost.exe"
                | "python.exe"
                | "pythonw.exe"
                | "javaw.exe"
                | "quitter.exe"
        )
        && (web(&a.id) || exe != "chrome_proxy.exe")
}
fn rank(a: &App) -> u8 {
    let priority = if a.link.contains("/User Pinned/TaskBar/") {
        6
    } else if !a.link.is_empty() {
        4
    } else if a.id.starts_with("package:") {
        2
    } else {
        1
    };
    priority - u8::from(!a.link.is_empty() && clean_name(stem(&a.link), &[]) != stem(&a.link))
}
pub(crate) type Catalog = BTreeMap<String, App>;
pub(crate) fn catalog() -> Catalog {
    let _com = Apartment::enter();
    let mut paths = registry_paths();
    let mut catalog = Catalog::new();
    for key in ["APPDATA", "ProgramData"] {
        if let Some(base) = env_path(key) {
            links(
                &format!("{base}/Microsoft/Windows/Start Menu/Programs"),
                8,
                &mut paths,
            );
            if key == "APPDATA" {
                links(
                    &format!("{base}/Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar"),
                    1,
                    &mut paths,
                )
            }
        }
    }
    if let Some(base) = env_path("LOCALAPPDATA") {
        let mut special = Vec::new();
        links(
            &format!("{base}/FlowLauncher/IconShortcuts"),
            0,
            &mut special,
        );
        paths.extend(
            special
                .into_iter()
                .filter(|p| p.to_ascii_lowercase().contains("iobit")),
        );
        let root = format!("{base}/Google/Chrome/User Data/Default/Web Applications");
        if local(&root) {
            if let Ok(entries) = fs::read_dir(&root) {
                for e in entries.flatten() {
                    let Some(id) = web_id(&e.file_name().to_string_lossy()) else {
                        continue;
                    };
                    let dir = normalized(&e.path().to_string_lossy());
                    let mut chrome = Vec::new();
                    links(&dir, 0, &mut chrome);
                    if !chrome.is_empty() {
                        paths.extend(chrome);
                        if let Ok(files) = fs::read_dir(&dir) {
                            let mut icons: Vec<_> = files
                                .flatten()
                                .filter(|f| {
                                    f.file_name()
                                        .to_string_lossy()
                                        .to_ascii_lowercase()
                                        .ends_with(".ico")
                                        && local(&normalized(&f.path().to_string_lossy()))
                                })
                                .collect();
                            icons.sort_by_key(|f| f.metadata().and_then(|m| m.modified()).ok());
                            if let Some(icon) = icons.last() {
                                let icon = normalized(&icon.path().to_string_lossy());
                                catalog.insert(
                                    id.clone(),
                                    App {
                                        id,
                                        name: stem(&icon).to_owned(),
                                        icon,
                                        link: String::new(),
                                        path: String::new(),
                                    },
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    paths.sort();
    paths.dedup();
    for p in paths {
        if skip(&p) {
            continue;
        }
        let Some(a) = resolve(&p).filter(installed) else {
            continue;
        };
        if !catalog
            .get(&a.id)
            .is_some_and(|prev| rank(prev) >= rank(&a))
        {
            catalog.insert(a.id.clone(), a);
        }
    }
    for a in store_programs().unwrap_or_default() {
        if !catalog
            .get(&a.id)
            .is_some_and(|prev| rank(prev) >= rank(&a))
        {
            catalog.insert(a.id.clone(), a);
        }
    }
    catalog
}

pub(crate) fn present(a: &App, catalog: &Catalog) -> App {
    let mut item = a.clone();
    let own = (!item.link.is_empty())
        .then(|| resolve(&item.link))
        .flatten()
        .filter(|e| e.id == a.id);
    if own.is_none() {
        item.link.clear()
    }
    if let Some(choice) = own.as_ref().or_else(|| catalog.get(&item.id)) {
        item.name = choice.name.clone();
        if choice.icon.to_ascii_lowercase().ends_with(".ico")
            && (item.icon.is_empty() || item.icon == item.path || !local(&item.icon))
        {
            item.icon = choice.icon.clone()
        }
    } else if !web(&a.id)
        && !a.id.starts_with("package:")
        && !matches!(a.id.as_str(), "steam" | "epic" | "iobit")
    {
        let names = products(&a.path);
        if (item.name.is_empty() || clean_name(&item.name, &[]).eq_ignore_ascii_case(stem(&a.path)))
            && !names.is_empty()
        {
            item.name = names[0].clone()
        }
        item.name = clean_name(&item.name, &names);
    }
    if a.id
        .starts_with("package:microsoft.windowsterminalpreview:")
    {
        item.name = "Windows Terminal Preview".into()
    }
    item
}
fn missing(p: &str) -> bool {
    if !valid(p) {
        return false;
    }
    unsafe {
        if GetDriveTypeW(native(&p[..3]).as_ptr()) != 3 {
            return false;
        }
        let path = native(p);
        GetFileAttributesW(path.as_ptr()) == INVALID_FILE_ATTRIBUTES
            && matches!(GetLastError(), ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND)
    }
}
pub(crate) fn uninstalled(a: &App) -> bool {
    let p = normalized(&a.path);
    if identity(&p) != a.id || matches!(a.id.as_str(), "epic" | "steam" | "iobit") || !missing(&p) {
        return false;
    }
    let lower = p.to_lowercase();
    if let Some((_, tail)) = lower.split_once("/windowsapps/") {
        let Some((dir, _)) = tail.split_once('/') else {
            return false;
        };
        let parts: Vec<_> = dir.split('_').collect();
        return parts.len() == 5
            && package_names(&format!("{}_{}", parts[0], parts[4])).is_some_and(|n| n.is_empty());
    }
    for base in [
        env_path("ProgramFiles"),
        env_path("ProgramFiles(x86)"),
        env_path("LOCALAPPDATA").map(|s| format!("{s}/Programs")),
    ]
    .into_iter()
    .flatten()
    {
        let Some(tail) = lower.strip_prefix(&format!("{}/", base.to_lowercase())) else {
            continue;
        };
        let Some((dir, _)) = tail.split_once('/') else {
            return false;
        };
        if !local(&base) || !missing(&format!("{base}/{dir}")) {
            return false;
        }
        let path = wide(&format!(r"{}\{}", APPS, tail.rsplit('/').next().unwrap()));
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
                let mut key = null_mut();
                let err =
                    unsafe { RegOpenKeyExW(hive, path.as_ptr(), 0, KEY_READ | view, &mut key) };
                if err == 0 {
                    unsafe {
                        RegCloseKey(key);
                    }
                }
                if !matches!(err, ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) {
                    return false;
                }
            }
        }
        return true;
    }
    false
}
pub fn apps_with_usage() -> Vec<(App, bool, u64)> {
    let mut map = catalog();
    let usage = crate::runtime::memory();
    let mut first = crate::runtime::open_apps(&map);
    first.sort_by_cached_key(|a| {
        (
            std::cmp::Reverse(usage.get(&a.id).copied().unwrap_or(0)),
            a.name.to_lowercase(),
        )
    });
    for a in &first {
        map.remove(&a.id);
    }
    let mut rest: Vec<_> = map.into_values().collect();
    rest.sort_by_cached_key(|a| (!web(&a.id), a.name.to_lowercase()));
    let count = first.len();
    first.extend(rest);
    first
        .into_iter()
        .enumerate()
        .map(|(i, a)| {
            let bytes = usage.get(&a.id).copied().unwrap_or_default();
            (a, i < count, bytes)
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notification_settings() {
        assert!(terminal_tray(
            "{/* ok */\"minimizeToNotificationArea\":true// ok\n}"
        ));
        for bad in [
            r#"{"profiles":{"minimizeToNotificationArea":true}}"#,
            r#"{"text":"// minimizeToNotificationArea true"}"#,
            "{/*broken",
            r#"{"minimizeToNotificationArea":"true"}"#,
        ] {
            assert!(!terminal_tray(bad))
        }
        assert!(torrent_tray("[Preferences]\nGeneral\\MinimizeToTray=true"));
        assert!(!torrent_tray(
            "[Preferences]\nGeneral\\MinimizeToTray=true\nGeneral\\SystrayEnabled=false"
        ));
    }
    #[test]
    fn identifiers() {
        assert_eq!(clean_name("Awesome (3) (2)", &[]), "Awesome");
        assert_eq!(
            clean_name("Awesome (3)", &["Awesome (3)".into()]),
            "Awesome (3)"
        );
        assert!(web_id("--app-id=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").is_some());
        assert!(web_id("--app-id=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaq").is_none());
        for p in [
            "//srv/share",
            "C:/./test",
            "C:/../a",
            "C:/x:stream",
            "C:/x \u{0}",
        ] {
            assert!(!valid(p))
        }
        assert!(valid("C:/Program Files/Test.exe"));
    }
    #[test]
    fn manifest() {
        let _com = Apartment::enter();
        let xml = r#"<Package xmlns="urn:test"><Applications><Application Id="One" Executable="Test\A.exe"/><Application Id="Two" Executable="..\B.exe"/></Applications></Package>"#;
        assert_eq!(manifest_exe(xml, "One").as_deref(), Some("Test/A.exe"));
        assert_eq!(manifest_exe(xml, "Two"), None);
    }
}
