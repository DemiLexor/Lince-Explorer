//! Portapapeles de archivos compatible con el Explorador: CF_HDROP + "Preferred DropEffect".
//! Lo que se copia aquí se puede pegar en el Explorador, el escritorio u otras apps, y al revés.

use std::path::PathBuf;

use windows::Win32::{
    Foundation::{HANDLE, HGLOBAL},
    System::{
        DataExchange::{
            CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable,
            OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
        },
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        Ole::CF_HDROP,
    },
    UI::Shell::{DROPFILES, DragQueryFileW, HDROP},
};
use windows::core::w;

use super::wide::wide;

const DROPEFFECT_COPY: u32 = 1;
const DROPEFFECT_MOVE: u32 = 2;

struct Clip;
impl Clip {
    fn open() -> Option<Self> {
        // Otro programa puede tenerlo abierto un instante: se reintenta.
        for _ in 0..10 {
            if unsafe { OpenClipboard(None) }.is_ok() {
                return Some(Clip);
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        None
    }
}
impl Drop for Clip {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

fn effect_format() -> u32 {
    unsafe { RegisterClipboardFormatW(w!("Preferred DropEffect")) }
}

unsafe fn global_with(bytes: &[u8]) -> Option<HGLOBAL> {
    unsafe {
        let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).ok()?;
        let p = GlobalLock(h) as *mut u8;
        if p.is_null() {
            return None;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = GlobalUnlock(h);
        Some(h)
    }
}

/// Pone `paths` en el portapapeles; `cut` = cortar (mover al pegar).
pub fn set_files(paths: &[PathBuf], cut: bool) -> Result<(), String> {
    let header = std::mem::size_of::<DROPFILES>();
    let mut names: Vec<u16> = Vec::new();
    for p in paths {
        names.extend(wide(p));
    }
    names.push(0);
    let mut bytes = vec![0u8; header];
    let df = DROPFILES {
        pFiles: header as u32,
        fWide: true.into(),
        ..Default::default()
    };
    unsafe {
        std::ptr::copy_nonoverlapping(&df as *const DROPFILES as *const u8, bytes.as_mut_ptr(), header);
    }
    bytes.extend(names.iter().flat_map(|c| c.to_le_bytes()));
    let effect = if cut { DROPEFFECT_MOVE } else { DROPEFFECT_COPY };

    let _clip = Clip::open().ok_or("El portapapeles está ocupado")?;
    unsafe {
        EmptyClipboard().map_err(|e| e.message())?;
        let h = global_with(&bytes).ok_or("Sin memoria para el portapapeles")?;
        SetClipboardData(CF_HDROP.0 as u32, Some(HANDLE(h.0))).map_err(|e| e.message())?;
        if let Some(h) = global_with(&effect.to_le_bytes()) {
            let _ = SetClipboardData(effect_format(), Some(HANDLE(h.0)));
        }
    }
    Ok(())
}

/// Archivos del portapapeles y si se cortaron.
pub fn get_files() -> Option<(Vec<PathBuf>, bool)> {
    unsafe { IsClipboardFormatAvailable(CF_HDROP.0 as u32) }.ok()?;
    let _clip = Clip::open()?;
    unsafe {
        let h = GetClipboardData(CF_HDROP.0 as u32).ok()?;
        let hdrop = HDROP(h.0);
        let n = DragQueryFileW(hdrop, u32::MAX, None);
        let mut out = Vec::with_capacity(n as usize);
        for i in 0..n {
            let len = DragQueryFileW(hdrop, i, None) as usize;
            let mut buf = vec![0u16; len + 1];
            DragQueryFileW(hdrop, i, Some(&mut buf));
            out.push(PathBuf::from(String::from_utf16_lossy(&buf[..len])));
        }
        let mut cut = false;
        if let Ok(e) = GetClipboardData(effect_format()) {
            let p = GlobalLock(HGLOBAL(e.0)) as *const u32;
            if !p.is_null() {
                cut = *p & DROPEFFECT_MOVE != 0;
                let _ = GlobalUnlock(HGLOBAL(e.0));
            }
        }
        Some((out, cut))
    }
}

pub fn has_files() -> bool {
    unsafe { IsClipboardFormatAvailable(CF_HDROP.0 as u32) }.is_ok()
}

/// Texto del portapapeles (CF_UNICODETEXT).
pub fn get_text() -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;
    unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) }.ok()?;
    let _clip = Clip::open()?;
    unsafe {
        let h = GetClipboardData(CF_UNICODETEXT).ok()?;
        let p = GlobalLock(HGLOBAL(h.0)) as *const u16;
        if p.is_null() {
            return None;
        }
        let mut len = 0usize;
        while *p.add(len) != 0 {
            len += 1;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        let _ = GlobalUnlock(HGLOBAL(h.0));
        Some(s)
    }
}
