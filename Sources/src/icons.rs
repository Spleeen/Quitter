// Quitter - extraction et ajustement des icônes Windows, cache par résolution.
// Révision : 01/01/2027. Usage : module interne de rendu de Quitter.
use super::*;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, GetDriveTypeW, GetFileAttributesW, INVALID_FILE_ATTRIBUTES,
};
const SIDE: usize = 96;
pub struct Icon(HBITMAP);
impl Drop for Icon {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                DeleteObject(self.0);
            }
        }
    }
}
unsafe fn dib(side: i32) -> (HBITMAP, *mut [u8; 4]) {
    let mut info = BITMAPINFO::default();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: 40,
        biWidth: side,
        biHeight: -side,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB,
        ..Default::default()
    };
    let mut ptr = null_mut();
    let image = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
    (image, ptr.cast())
}
// Read local executable resources without launching the program or resolving shortcuts.
unsafe fn extract(path: &str) -> Option<Vec<[u8; 4]>> {
    let path = path.replace('/', "\\");
    let b = path.as_bytes();
    if b.len() < 4
        || !b[0].is_ascii_alphabetic()
        || &b[1..3] != b":\\"
        || path[3..].contains([':', '\0'])
        || ![".ico", ".exe", ".dll"]
            .iter()
            .any(|e| path.to_ascii_lowercase().ends_with(e))
    {
        return None;
    }
    if !matches!(GetDriveTypeW(wide(&path[..3]).as_ptr()), 2 | 3 | 6) {
        return None;
    }
    let native = wide(&path);
    let attr = GetFileAttributesW(native.as_ptr());
    if attr == INVALID_FILE_ATTRIBUTES || attr & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return None;
    }
    let mut h = null_mut();
    let n = SIDE as i32;
    if PrivateExtractIconsW(native.as_ptr(), 0, n, n, &mut h, null_mut(), 1, 0) != 1 || h.is_null()
    {
        return None;
    }
    let (bmp, p) = dib(n);
    let dc = CreateCompatibleDC(null_mut());
    let mut result = None;
    if !bmp.is_null() && !p.is_null() && !dc.is_null() {
        let old = SelectObject(dc, bmp);
        std::ptr::write_bytes(p, 0, SIDE * SIDE);
        if DrawIconEx(dc, 0, 0, h, n, n, 0, null_mut(), DI_NORMAL) != 0 {
            GdiFlush();
            let src = std::slice::from_raw_parts(p, SIDE * SIDE);
            if src.iter().any(|a| a[3] >= 12) {
                result = Some(src.to_vec())
            }
        }
        SelectObject(dc, old);
    }
    DeleteDC(dc);
    DeleteObject(bmp);
    DestroyIcon(h);
    result
}
// Integrate premultiplied BGRA samples over each destination pixel, so
// small logos and transparent edges stay sharp at fractional display scales.
fn normalize(src: &[[u8; 4]], n: usize, dst: &mut [[u8; 4]]) {
    let (mut l, mut t, mut r, mut b) = (SIDE, SIDE, 0, 0);
    let (mut light, mut dark, mut opaque) = (0, 0, 0);
    for (i, &[blue, green, red, alpha]) in src.iter().enumerate() {
        if alpha < 12 {
            continue;
        }
        let (x, y) = (i % SIDE, i / SIDE);
        l = l.min(x);
        t = t.min(y);
        r = r.max(x + 1);
        b = b.max(y + 1);
        if alpha >= 160 {
            let gray =
                (11 * red as u32 + 16 * green as u32 + 5 * blue as u32) * 255 / (32 * alpha as u32);
            light += (gray > 232) as usize;
            dark += (gray < 23) as usize;
            opaque += 1;
        }
    }
    if r <= l || b <= t {
        return;
    }
    let plate = opaque > 0 && light.max(dark) * 100 > opaque * 96;
    let side = if plate { (n * 72 / 88).max(1) } else { n };
    if plate {
        let fill = if light > dark {
            [0x2b, 0x25, 0x21, 255]
        } else {
            [0xf7, 0xf6, 0xf5, 255]
        };
        let radius = (n / 4) as i32;
        for (i, px) in dst.iter_mut().enumerate() {
            let x = (i % n).min(n - 1 - i % n) as i32;
            let y = (i / n).min(n - 1 - i / n) as i32;
            if (radius - x).max(0).pow(2) + (radius - y).max(0).pow(2) <= radius.pow(2) {
                *px = fill
            }
        }
    }
    let (w, h) = (r - l, b - t);
    let span = w.max(h);
    let (dw, dh) = ((w * side / span).max(1), (h * side / span).max(1));
    for y in 0..dh {
        for x in 0..dw {
            let mut sum = [0usize; 4];
            for sy in y * h / dh..((y + 1) * h).div_ceil(dh) {
                let wy = ((sy + 1) * dh).min((y + 1) * h) - (sy * dh).max(y * h);
                for sx in x * w / dw..((x + 1) * w).div_ceil(dw) {
                    let wx = ((sx + 1) * dw).min((x + 1) * w) - (sx * dw).max(x * w);
                    let pixel = src[(t + sy) * SIDE + l + sx];
                    for k in 0..4 {
                        sum[k] += wy * wx * pixel[k] as usize
                    }
                }
            }
            let p = &mut dst[(y + (n - dh) / 2) * n + x + (n - dw) / 2];
            let a = (sum[3] + w * h / 2) / (w * h);
            for k in 0..4 {
                p[k] = ((sum[k] + w * h / 2) / (w * h) + (p[k] as usize * (255 - a) + 127) / 255)
                    .min(255) as u8
            }
        }
    }
}
impl Icon {
    pub unsafe fn load(a: &App, n: i32) -> Self {
        let mut out = Self(null_mut());
        if !(1..=512).contains(&n) {
            return out;
        }
        if let Some(source) = extract(&a.icon).or_else(|| extract(&a.path)) {
            let (bmp, ptr) = dib(n);
            if !bmp.is_null() && !ptr.is_null() {
                let pixels = std::slice::from_raw_parts_mut(ptr, (n * n) as usize);
                pixels.fill([0; 4]);
                normalize(&source, n as usize, pixels);
                out.0 = bmp
            }
        }
        out
    }
    pub unsafe fn draw(&self, dc: HDC, x: i32, y: i32, n: i32) -> bool {
        if self.0.is_null() {
            return false;
        }
        let tmp = CreateCompatibleDC(dc);
        if tmp.is_null() {
            return false;
        }
        let old = SelectObject(tmp, self.0);
        let ok = GdiAlphaBlend(
            dc,
            x,
            y,
            n,
            n,
            tmp,
            0,
            0,
            n,
            n,
            BLENDFUNCTION {
                BlendOp: 0,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: 1,
            },
        );
        SelectObject(tmp, old);
        DeleteDC(tmp);
        ok != 0
    }
}
#[test]
fn scaled_icons() {
    let mut image = vec![[0u8; 4]; SIDE * SIDE];
    for y in 16..80 {
        for x in 8..88 {
            image[y * SIDE + x] = [5, 90, 120, 255];
        }
    }
    for n in [22, 28, 33, 44, 55, 66, 88] {
        let mut out = vec![[0; 4]; n * n];
        normalize(&image, n, &mut out);
        assert_eq!(out[n * (n / 2) + n / 2], [5, 90, 120, 255]);
        assert_eq!(out[0], [0; 4]);
    }
}

#[cfg(feature = "quick")]
pub fn png_icon(a: &App) -> Option<Vec<u8>> {
    let source = unsafe { extract(&a.icon).or_else(|| extract(&a.path))? };
    let mut pixels = vec![[0u8; 4]; 48 * 48];
    normalize(&source, 48, &mut pixels);
    for p in &mut pixels {
        p.swap(0, 2);
        let alpha = p[3] as u32;
        if alpha > 0 {
            for v in &mut p[..3] {
                *v = ((*v as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, 48, 48);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .ok()?
        .write_image_data(pixels.as_flattened())
        .ok()?;
    Some(out)
}
