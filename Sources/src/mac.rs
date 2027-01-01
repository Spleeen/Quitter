// Quitter - macOS application discovery for the UI preview. No window control.
// Date: 01/01/2027
use crate::model::App;
use std::path::{Path, PathBuf};
pub fn resolve(path: &str) -> Option<App> {
    let p = Path::new(path);
    if !p.is_absolute()
        || p.extension()?.to_str()? != "app"
        || !p.join("Contents/Info.plist").is_file()
    {
        return None;
    }
    let mut a = App::exe(path);
    a.id = p.canonicalize().ok()?.to_string_lossy().into_owned();
    a.name = p.file_stem()?.to_str()?.into();
    Some(a)
}
pub fn apps_with_usage() -> Vec<(App, bool, u64)> {
    let mut folders = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
        PathBuf::from("/System/Applications/Utilities"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        folders.push(PathBuf::from(home).join("Applications"))
    }
    let mut apps = Vec::new();
    for dir in folders {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if let Some(a) = entry.path().to_str().and_then(resolve) {
                apps.push((a, false, 0))
            }
        }
    }
    apps.sort_by_cached_key(|a| a.0.name.to_lowercase());
    apps
}
pub fn png_icon(_: &App) -> Option<Vec<u8>> {
    None
}
pub fn tray_supported(_: &App) -> bool {
    false
}
pub fn startup() -> bool {
    false
}
pub fn set_startup(_: bool) -> bool {
    false
}
