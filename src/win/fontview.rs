//! Vista previa de una fuente (.ttf, .otf, .ttc, .fon) sin instalarla: se carga en memoria
//! solo para este proceso (`AddFontMemResourceEx`) y se dibuja con GDI una hoja de muestra
//! como la del Catálogo Tipográfico de macOS: nombre, alfabeto, cifras y la frase a varios
//! tamaños.

use std::path::Path;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::*;
use windows::core::PCWSTR;

use super::preview::Frame;

pub fn is_font(ext: &str) -> bool {
    matches!(ext, "ttf" | "otf" | "ttc" | "otc")
}

fn be16(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes(d.get(o..o + 2)?.try_into().ok()?))
}
fn be32(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(o..o + 4)?.try_into().ok()?))
}

#[derive(Debug, Default, PartialEq)]
pub struct FontInfo {
    pub family: String,
    pub full: String,
    pub weight: u16,
    pub italic: bool,
}

/// Lee el nombre, el peso y si es cursiva de las tablas `name` y `OS/2` (la primera fuente si
/// es una colección).
pub fn info(d: &[u8]) -> Option<FontInfo> {
    let base = if d.get(0..4)? == b"ttcf" { be32(d, 12)? as usize } else { 0 };
    let n = be16(d, base + 4)? as usize;
    let table = |tag: &[u8]| -> Option<usize> {
        (0..n).find_map(|k| {
            let r = base + 12 + k * 16;
            (d.get(r..r + 4)? == tag).then(|| be32(d, r + 8).map(|o| o as usize)).flatten()
        })
    };
    let mut out = FontInfo { weight: 400, ..Default::default() };
    if let Some(t) = table(b"OS/2") {
        out.weight = be16(d, t + 4).unwrap_or(400);
        out.italic = be16(d, t + 62).is_some_and(|s| s & 1 != 0);
    }
    let t = table(b"name")?;
    let count = be16(d, t + 2)? as usize;
    let strings = t + be16(d, t + 4)? as usize;
    // (prioridad, texto) para cada nombre que interesa.
    let mut best: [(u8, String); 2] = Default::default();
    for k in 0..count {
        let r = t + 6 + k * 12;
        let (plat, lang, id) = (be16(d, r)?, be16(d, r + 4)?, be16(d, r + 6)?);
        let slot = match id {
            1 | 16 => 0,
            4 => 1,
            _ => continue,
        };
        let (len, off) = (be16(d, r + 8)? as usize, be16(d, r + 10)? as usize);
        let Some(raw) = d.get(strings + off..strings + off + len) else { continue };
        let (text, mut prio) = match plat {
            3 | 0 => (String::from_utf16_lossy(&raw.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()), 2),
            1 => (raw.iter().map(|&b| b as char).collect(), 1),
            _ => continue,
        };
        if plat == 3 && lang == 0x409 {
            prio += 2;
        }
        // El nombre de familia «tipográfica» (16) agrupa pesos: para GDI vale el 1.
        if id == 16 {
            prio = 0;
        }
        if prio > best[slot].0 && !text.trim().is_empty() {
            best[slot] = (prio, text);
        }
    }
    out.family = std::mem::take(&mut best[0].1);
    out.full = std::mem::take(&mut best[1].1);
    if out.full.is_empty() {
        out.full = out.family.clone();
    }
    (!out.family.is_empty()).then_some(out)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// La hoja de muestra, de `width` píxeles de ancho.
pub fn render(path: &Path, width: i32) -> Option<Frame> {
    let data = std::fs::read(super::wide::long_path(path)).ok()?;
    if data.len() > 64 << 20 {
        return None;
    }
    let fi = info(&data)?;
    let width = width.clamp(320, 1400);
    let k = width as f32 / 900.0;
    let px = |v: f32| (v * k).round() as i32;
    let pangram = "El veloz murciélago hindú comía feliz cardillo y kiwi.";
    let mut lines: Vec<(String, i32, bool)> = vec![
        (fi.full.clone(), px(15.0), false),
        ("Aa Bb Cc Ññ".into(), px(84.0), true),
        ("ABCDEFGHIJKLMNÑOPQRSTUVWXYZ".into(), px(34.0), true),
        ("abcdefghijklmnñopqrstuvwxyz".into(), px(34.0), true),
        ("0123456789 ¿?¡!.,;:«»()&@€$%".into(), px(34.0), true),
    ];
    for s in [12.0, 18.0, 24.0, 36.0, 48.0, 72.0] {
        lines.push((format!("{} pt", s as i32), px(11.0), false));
        lines.push((pangram.into(), px(s * 1.333), true));
    }
    let margin = px(24.0);
    let height: i32 = margin * 2 + lines.iter().map(|l| (l.1 as f32 * 1.25) as i32 + px(4.0)).sum::<i32>();
    unsafe {
        let mut n = 0u32;
        let h = AddFontMemResourceEx(data.as_ptr() as _, data.len() as u32, None, &mut n);
        if h.is_invalid() || n == 0 {
            return None;
        }
        let dc = CreateCompatibleDC(None);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: width, biHeight: -height, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(Some(dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(dc);
            let _ = RemoveFontMemResourceEx(h);
            return None;
        };
        let old = SelectObject(dc, bmp.into());
        let all = RECT { left: 0, top: 0, right: width, bottom: height };
        FillRect(dc, &all, HBRUSH(GetStockObject(WHITE_BRUSH).0));
        SetBkMode(dc, TRANSPARENT);
        let face = wide(&fi.family);
        let ui_face = wide("Segoe UI");
        let mut y = margin;
        for (text, size, sample) in &lines {
            let f = CreateFontW(
                -size,
                0,
                0,
                0,
                if *sample { fi.weight as i32 } else { 400 },
                (*sample && fi.italic) as u32,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_TT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                0,
                PCWSTR(if *sample { face.as_ptr() } else { ui_face.as_ptr() }),
            );
            let prev = SelectObject(dc, f.into());
            SetTextColor(dc, windows::Win32::Foundation::COLORREF(if *sample { 0x1a1a1a } else { 0x8a8a8a }));
            let w: Vec<u16> = text.encode_utf16().collect();
            let _ = TextOutW(dc, margin, y, &w);
            SelectObject(dc, prev);
            let _ = DeleteObject(f.into());
            y += (*size as f32 * 1.25) as i32 + px(4.0);
        }
        let _ = GdiFlush();
        let len = (width * height * 4) as usize;
        let src = std::slice::from_raw_parts(bits as *const u8, len);
        let mut rgba = Vec::with_capacity(len);
        for p in src.chunks_exact(4) {
            rgba.extend_from_slice(&[p[2], p[1], p[0], 255]);
        }
        SelectObject(dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        let _ = RemoveFontMemResourceEx(h);
        Some(Frame { size: [width as usize, height as usize], rgba })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_y_dibuja_una_fuente_del_sistema() {
        let dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or("C:\\Windows".into())).join("Fonts");
        let p = ["segoeui.ttf", "arial.ttf", "consola.ttf"].iter().map(|n| dir.join(n)).find(|p| p.exists()).expect("una fuente");
        let fi = info(&std::fs::read(&p).unwrap()).unwrap();
        assert!(!fi.family.is_empty() && fi.weight >= 100, "{fi:?}");
        let f = render(&p, 600).unwrap();
        assert_eq!(f.size[0], 600);
        // Hay tinta: píxeles oscuros sobre el blanco.
        assert!(f.rgba.chunks_exact(4).filter(|p| p[0] < 100).count() > 2000);
        // Una colección también se entiende.
        if let Some(ttc) = ["cambria.ttc", "msgothic.ttc"].iter().map(|n| dir.join(n)).find(|p| p.exists()) {
            assert!(info(&std::fs::read(&ttc).unwrap()).is_some());
        }
    }
}
