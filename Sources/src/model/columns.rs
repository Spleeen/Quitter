// Quitter - restore the legacy QSettings table layout without writing HKCU.
// Date : 01/01/2027
use super::V;
#[cfg(windows)]
use super::wide;
use std::{
    path::{Path, PathBuf},
    ptr::null_mut,
};
#[cfg(windows)]
use windows_sys::Win32::{Foundation::ERROR_SUCCESS, System::Registry::*};

const TABLE: &str = r"Software\QuitterLocal\Quitter\table";
const DEFAULT_WIDTHS: [i32; 4] = [220, 96, 160, 128];
const MIN_WIDTHS: [i32; 4] = [112, 84, 108, 100];
const DEFAULT_ORDER: [i32; 5] = [0, 1, 2, 3, 4];

fn profile() -> Option<PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")?;
    let dir = PathBuf::from(root);
    dir.is_absolute()
        .then(|| dir.join("QuitterLocal/Quitter/regles.json"))
}

// Numeric QVariantList entries are NUL-separated decimal UTF-16 strings.
fn parse_list<const N: usize>(data: &[u16]) -> Option<[i32; N]> {
    let payload = data.strip_suffix(&[0, 0])?;
    let mut parts = payload.split(|&v| v == 0);
    let mut result = [0; N];
    for value in &mut result {
        let text = String::from_utf16(parts.next()?).ok()?;
        *value = text.trim().parse().ok()?;
    }
    parts.next().is_none().then_some(result)
}
#[cfg(windows)]
fn read_list<const N: usize>(key: &str) -> Option<[i32; N]> {
    let mut buf = [0u16; 128];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(TABLE).as_ptr(),
            wide(key).as_ptr(),
            RRF_RT_REG_MULTI_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status != ERROR_SUCCESS || size % 2 != 0 {
        return None;
    }
    parse_list(buf.get(..size as usize / 2)?)
}
fn order(mut raw: [i32; 5]) -> [i32; 5] {
    let mut sorted = raw;
    sorted.sort_unstable();
    if sorted != DEFAULT_ORDER {
        return DEFAULT_ORDER;
    }
    // Qt always restores the remove button at the right edge.
    if let Some(i) = raw.iter().position(|v| *v == 4) {
        raw[i..].rotate_left(1);
    }
    raw
}

fn layout(
    raw: &V,
    production: bool,
    read_widths: impl FnOnce() -> Option<[i32; 4]>,
    read_order: impl FnOnce() -> Option<[i32; 5]>,
) -> ([i32; 4], [i32; 5]) {
    let mut widths = match raw.get("columnWidths") {
        Some(value) => {
            let mut w = DEFAULT_WIDTHS;
            if let Ok(cols) = serde_json::from_value::<[i32; 3]>(value.clone()) {
                w[1..].copy_from_slice(&cols)
            }
            if let Some(name) = raw
                .get("columnNameWidth")
                .and_then(V::as_i64)
                .and_then(|v| i32::try_from(v).ok())
            {
                w[0] = name
            }
            w
        }
        None if production => read_widths().unwrap_or(DEFAULT_WIDTHS),
        _ => DEFAULT_WIDTHS,
    };
    for (value, low) in widths.iter_mut().zip(MIN_WIDTHS) {
        *value = (*value).clamp(low, 4096)
    }
    let stored = match raw.get("columnOrder") {
        Some(value) => serde_json::from_value::<[i32; 5]>(value.clone()).ok(),
        None if production => read_order(),
        _ => None,
    };
    (widths, order(stored.unwrap_or(DEFAULT_ORDER)))
}
pub(super) fn restore(path: &Path, raw: &V) -> ([i32; 4], [i32; 5]) {
    #[cfg(not(windows))]
    return layout(raw, false, || None, || None);
    #[cfg(windows)]
    {
        let production = profile().as_deref() == Some(path);
        layout(
            raw,
            production,
            || read_list("widths"),
            || read_list("order"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn qsettings_multi_sz() {
        let bytes = "220\0 98\x00160\x00128\0\0"
            .encode_utf16()
            .collect::<Vec<_>>();
        assert_eq!(parse_list(&bytes), Some([220, 98, 160, 128]));
        assert_eq!(parse_list::<3>(&bytes), None);
        assert_eq!(parse_list::<4>(&bytes[..bytes.len() - 1]), None);
        for invalid in [
            "\0\0",
            "1\0x\x003\x004\0\0",
            "1\0\x003\x004\0\0",
            "1\x002\x003\x002147483648\0\0",
        ] {
            assert!(parse_list::<4>(&invalid.encode_utf16().collect::<Vec<_>>()).is_none());
        }
    }
    #[test]
    fn bounded_sizes_and_pinned_remove() {
        let (w, o) = layout(
            &json!({}),
            true,
            || Some([700, 68, 8000, -5]),
            || Some([2, 4, 0, 3, 1]),
        );
        assert_eq!(w, [700, 84, 4096, 100]);
        assert_eq!(o, [2, 0, 3, 1, 4]);
        for malformed in [[0, 0, 2, 3, 4], [-1, 1, 2, 3, 4], [0, 1, 2, 3, 5]] {
            assert_eq!(order(malformed), DEFAULT_ORDER)
        }
    }
    #[test]
    fn never_overlay_existing_settings_or_other_profiles() {
        let (w, o) = layout(&json!({}), false, || unreachable!(), || unreachable!());
        assert_eq!((w, o), (DEFAULT_WIDTHS, DEFAULT_ORDER));
        let (w, o) = layout(
            &json!({"columnNameWidth":350,"columnWidths":[95,131,144],"columnOrder":[2,1,0,3,4]}),
            true,
            || unreachable!(),
            || unreachable!(),
        );
        assert_eq!(w, [350, 95, 131, 144]);
        assert_eq!(o, [2, 1, 0, 3, 4]);
        let (w, o) = layout(
            &json!({"columnWidths":[99,120,105]}),
            true,
            || unreachable!(),
            || Some([2, 3, 0, 1, 4]),
        );
        assert_eq!(w, [220, 99, 120, 105]);
        assert_eq!(o, [2, 3, 0, 1, 4]);
        let (w, o) = layout(
            &json!({"columnOrder":[1,2,3,0,4]}),
            true,
            || Some([230, 121, 131, 140]),
            || unreachable!(),
        );
        assert_eq!(w, [230, 121, 131, 140]);
        assert_eq!(o, [1, 2, 3, 0, 4]);
    }
    #[test]
    fn json_roundtrip() {
        let path = std::env::temp_dir().join(format!("Quitter-layout-{}.json", std::process::id()));
        assert!(!path.exists());
        let mut c = super::super::Config::load(path.clone(), false, 0).unwrap();
        c.name_width = 380;
        c.widths = [105, 650, 126];
        c.order = [2, 1, 0, 3, 4];
        c.save().unwrap();
        let loaded = super::super::Config::load(path.clone(), false, 0);
        std::fs::remove_file(&path).unwrap();
        let loaded = loaded.unwrap();
        assert_eq!(loaded.name_width, c.name_width);
        assert_eq!(loaded.widths, c.widths);
        assert_eq!(loaded.order, c.order);
    }
    #[test]
    #[ignore = "Read-only profile verification. Requires explicit QUITTER_VERIFY_CURRENT_RULES=1."]
    #[cfg(windows)]
    fn live_read_only_layout() {
        assert!(std::env::var("QUITTER_VERIFY_CURRENT_RULES").as_deref() == Ok("1"));
        let path = profile().expect("No production profile");
        let before = std::fs::read(&path).expect("Cannot read production profile");
        let raw: V = serde_json::from_slice(&before).unwrap();
        let widths = read_list::<4>("widths").expect("No valid Qt widths");
        let order = read_list::<5>("order").expect("No valid Qt order");
        let mut sorted = order;
        sorted.sort_unstable();
        assert!(sorted == DEFAULT_ORDER);
        let c = super::super::Config::load(path.clone(), false, 0)
            .expect("Cannot load production profile");
        if raw.get("columnWidths").is_none() {
            let actual = [c.name_width, c.widths[0], c.widths[1], c.widths[2]];
            assert!(
                actual
                    .into_iter()
                    .zip(widths)
                    .zip(MIN_WIDTHS)
                    .all(|((a, b), m)| a == b.clamp(m, 4096))
            );
        }
        if raw.get("columnOrder").is_none() {
            let mut expected = order.into_iter().filter(|v| *v != 4).collect::<Vec<_>>();
            expected.push(4);
            assert!(c.order[..] == expected);
        }
        assert!(read_list("widths") == Some(widths) && read_list("order") == Some(order));
        assert!(std::fs::read(path).unwrap() == before);
        println!(
            "Column layout checked. Qt widths imported={}, order imported={}. Registry and JSON unchanged.",
            raw.get("columnWidths").is_none(),
            raw.get("columnOrder").is_none()
        );
    }
}
