//! Listado de carpetas con la vía Win32 más rápida: `FindFirstFileExW` con información básica
//! (sin nombre corto 8.3) y `FIND_FIRST_EX_LARGE_FETCH` (búferes grandes en el kernel).
//! Las entradas se entregan por lotes para que la interfaz muestre las primeras al instante.
//! Bloqueante: se llama siempre fuera del hilo de la interfaz.

use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        FIND_FIRST_EX_LARGE_FETCH, FindClose, FindExInfoBasic, FindExSearchNameMatch,
        FindFirstFileExW, FindNextFileW, WIN32_FIND_DATAW,
    },
};
use windows::core::PCWSTR;

use super::wide::{long_path, wide};
use crate::core::entry::{Entry, filetime_to_unix_ms};

#[derive(Debug, Clone)]
pub enum ListError {
    NotFound,
    AccessDenied,
    NotReady,
    NetworkPath,
    Cancelled,
    Os(u32),
}

impl std::fmt::Display for ListError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ListError::NotFound => write!(f, "La carpeta no existe"),
            ListError::AccessDenied => write!(f, "Acceso denegado"),
            ListError::NotReady => write!(f, "La unidad no está lista"),
            ListError::NetworkPath => write!(f, "No se encontró la ruta de red"),
            ListError::Cancelled => write!(f, "Cancelado"),
            ListError::Os(c) => write!(f, "Error del sistema al listar (código {c})"),
        }
    }
}

fn map_err(e: &windows::core::Error) -> ListError {
    // Los errores Win32 llegan como HRESULT 0x8007xxxx.
    let code = (e.code().0 as u32) & 0xFFFF;
    match code {
        2 | 3 | 123 | 267 => ListError::NotFound, // FILE/PATH_NOT_FOUND, INVALID_NAME, DIRECTORY
        5 => ListError::AccessDenied,
        21 => ListError::NotReady,
        53 | 67 | 1231 => ListError::NetworkPath,
        c => ListError::Os(c),
    }
}

struct FindHandle(HANDLE);
impl Drop for FindHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = FindClose(self.0);
        }
    }
}

/// Recorre las entradas crudas de `dir` (sin `.` ni `..`). Devuelve `false` desde `f` para parar.
pub fn for_each_raw(
    dir: &Path,
    mut f: impl FnMut(&WIN32_FIND_DATAW) -> bool,
) -> Result<(), ListError> {
    let pattern = wide(long_path(dir).join("*"));
    let mut data = WIN32_FIND_DATAW::default();
    let handle = unsafe {
        FindFirstFileExW(
            PCWSTR(pattern.as_ptr()),
            FindExInfoBasic,
            &mut data as *mut _ as *mut core::ffi::c_void,
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_LARGE_FETCH,
        )
    };
    let handle = match handle {
        Ok(h) => FindHandle(h),
        // La raíz de una unidad vacía no devuelve ni "." ni "..".
        Err(e) if (e.code().0 as u32) & 0xFFFF == 2 => return Ok(()),
        Err(e) => return Err(map_err(&e)),
    };
    loop {
        if !is_dot(&data.cFileName) && !f(&data) {
            return Ok(());
        }
        if unsafe { FindNextFileW(handle.0, &mut data) }.is_err() {
            return Ok(()); // ERROR_NO_MORE_FILES
        }
    }
}

fn is_dot(name: &[u16; 260]) -> bool {
    name[0] == b'.' as u16 && (name[1] == 0 || (name[1] == b'.' as u16 && name[2] == 0))
}

pub fn entry_from(d: &WIN32_FIND_DATAW) -> Entry {
    let len = d.cFileName.iter().position(|&c| c == 0).unwrap_or(260);
    Entry {
        name: String::from_utf16_lossy(&d.cFileName[..len]).into_boxed_str(),
        size: ((d.nFileSizeHigh as u64) << 32) | d.nFileSizeLow as u64,
        modified: filetime_to_unix_ms(
            ((d.ftLastWriteTime.dwHighDateTime as u64) << 32) | d.ftLastWriteTime.dwLowDateTime as u64,
        ),
        attrs: d.dwFileAttributes,
    }
}

/// Lista `dir` entregando lotes a `on_batch`. Comprueba `cancel` entre lotes.
///
/// Lee el directorio con `GetFileInformationByHandleEx(FileFullDirectoryInfo)`, sin pasar cada
/// entrada por un `WIN32_FIND_DATAW` de 592 bytes, y convierte los nombres ASCII con una sola
/// reserva. Si no se puede abrir así (algún sistema de archivos raro), con `FindFirstFileExW`.
pub fn list_dir(
    dir: &Path,
    batch: usize,
    cancel: &AtomicBool,
    on_batch: &mut dyn FnMut(Vec<Entry>),
) -> Result<usize, ListError> {
    match list_dir_blocks(dir, cancel, on_batch) {
        Some(r) => r,
        None => list_dir_find(dir, batch, cancel, on_batch),
    }
}

/// `None`: no se pudo abrir la carpeta de esta forma (se prueba con la otra).
fn list_dir_blocks(dir: &Path, cancel: &AtomicBool, on_batch: &mut dyn FnMut(Vec<Entry>)) -> Option<Result<usize, ListError>> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_LIST_DIRECTORY, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FileFullDirectoryInfo,
        FileFullDirectoryRestartInfo, GetFileInformationByHandleEx, OPEN_EXISTING,
    };
    let w = wide(long_path(dir));
    let h = unsafe {
        CreateFileW(
            PCWSTR(w.as_ptr()),
            FILE_LIST_DIRECTORY.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
    }
    .ok()?;
    struct H(HANDLE);
    impl Drop for H {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
    let h = H(h);
    // Cada llamada devuelve como mucho ~64 KB (unas 600 entradas): un búfer de ese tamaño,
    // reutilizado. Los lotes que se entregan juntan varias llamadas.
    let mut buf = vec![0u64; 64 * 1024 / 8];
    let mut out: Vec<Entry> = Vec::new();
    let mut total = 0usize;
    let mut first = true;
    // El primer lote, pequeño: lo primero sale antes en pantalla.
    let mut want = 1500usize;
    loop {
        let class = if first { FileFullDirectoryRestartInfo } else { FileFullDirectoryInfo };
        let ok = unsafe { GetFileInformationByHandleEx(h.0, class, buf.as_mut_ptr() as *mut _, (buf.len() * 8) as u32) };
        if ok.is_err() {
            if first {
                // Ni una entrada (o no lo admite): la otra forma da el error correcto.
                return None;
            }
            break;
        }
        first = false;
        entries_of_block(&buf, &mut out);
        if out.len() >= want {
            if cancel.load(Ordering::Relaxed) {
                return Some(Err(ListError::Cancelled));
            }
            total += out.len();
            on_batch(std::mem::take(&mut out));
            want = 16_384;
        }
    }
    if !out.is_empty() {
        total += out.len();
        on_batch(out);
    }
    Some(Ok(total))
}

/// Las entradas de un bloque de `FILE_FULL_DIR_INFO` encadenadas.
fn entries_of_block(buf: &[u64], out: &mut Vec<Entry>) {
    use windows::Win32::Storage::FileSystem::FILE_FULL_DIR_INFO;
    let base = buf.as_ptr() as *const u8;
    let end = std::mem::size_of_val(buf);
    let mut off = 0usize;
    while off + std::mem::size_of::<FILE_FULL_DIR_INFO>() <= end {
        // SAFETY: el sistema dejó estructuras alineadas a 8 encadenadas por `NextEntryOffset`.
        let info = unsafe { &*(base.add(off) as *const FILE_FULL_DIR_INFO) };
        let len = info.FileNameLength as usize / 2;
        let name = unsafe { std::slice::from_raw_parts(info.FileName.as_ptr(), len) };
        let dot = name == [b'.' as u16] || name == [b'.' as u16, b'.' as u16];
        if !dot {
            out.push(Entry {
                name: name_from_wide(name),
                size: info.EndOfFile as u64,
                modified: filetime_to_unix_ms(info.LastWriteTime as u64),
                attrs: info.FileAttributes,
            });
        }
        if info.NextEntryOffset == 0 {
            break;
        }
        off += info.NextEntryOffset as usize;
    }
}

/// UTF-16 → `Box<str>` con una sola reserva (los nombres casi siempre son ASCII).
fn name_from_wide(name: &[u16]) -> Box<str> {
    if name.iter().all(|&c| c < 0x80) {
        let v: Vec<u8> = name.iter().map(|&c| c as u8).collect();
        // SAFETY: todo ASCII.
        return unsafe { String::from_utf8_unchecked(v) }.into_boxed_str();
    }
    String::from_utf16_lossy(name).into_boxed_str()
}

fn list_dir_find(dir: &Path, batch: usize, cancel: &AtomicBool, on_batch: &mut dyn FnMut(Vec<Entry>)) -> Result<usize, ListError> {
    let mut buf = Vec::with_capacity(batch.min(4096));
    let mut total = 0usize;
    let mut cancelled = false;
    for_each_raw(dir, |d| {
        buf.push(entry_from(d));
        total += 1;
        if buf.len() >= batch {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                return false;
            }
            on_batch(std::mem::replace(&mut buf, Vec::with_capacity(batch)));
        }
        true
    })?;
    if cancelled {
        return Err(ListError::Cancelled);
    }
    if !buf.is_empty() {
        on_batch(buf);
    }
    Ok(total)
}

/// Atributos, tamaño y fecha de una ruta sin abrir el archivo (`GetFileAttributesExW`).
pub fn stat(path: &Path) -> Option<Entry> {
    use windows::Win32::Storage::FileSystem::{GetFileAttributesExW, GetFileExInfoStandard, WIN32_FILE_ATTRIBUTE_DATA};
    let w = wide(long_path(path));
    let mut d = WIN32_FILE_ATTRIBUTE_DATA::default();
    unsafe { GetFileAttributesExW(PCWSTR(w.as_ptr()), GetFileExInfoStandard, &mut d as *mut _ as *mut core::ffi::c_void) }.ok()?;
    Some(Entry {
        name: path.file_name().map_or_else(|| path.to_string_lossy().into(), |n| n.to_string_lossy().into()),
        size: ((d.nFileSizeHigh as u64) << 32) | d.nFileSizeLow as u64,
        modified: filetime_to_unix_ms(
            ((d.ftLastWriteTime.dwHighDateTime as u64) << 32) | d.ftLastWriteTime.dwLowDateTime as u64,
        ),
        attrs: d.dwFileAttributes,
    })
}

/// Lo que ocupa una carpeta con todo lo que tiene dentro (sin seguir enlaces). Las subcarpetas se
/// recorren en paralelo; para cuando `cancel` se activa.
pub fn dir_size(dir: &Path, cancel: &AtomicBool) -> u64 {
    use rayon::prelude::*;
    use crate::core::entry::{ATTR_DIRECTORY, ATTR_REPARSE};
    if cancel.load(Ordering::Relaxed) {
        return 0;
    }
    let mut files = 0u64;
    let mut subs = Vec::new();
    let _ = for_each_raw(dir, |d| {
        let a = d.dwFileAttributes;
        if a & ATTR_DIRECTORY != 0 {
            if a & ATTR_REPARSE == 0 {
                let len = d.cFileName.iter().position(|&c| c == 0).unwrap_or(260);
                subs.push(dir.join(String::from_utf16_lossy(&d.cFileName[..len])));
            }
        } else {
            files += ((d.nFileSizeHigh as u64) << 32) | d.nFileSizeLow as u64;
        }
        true
    });
    files + subs.par_iter().map(|s| dir_size(s, cancel)).sum::<u64>()
}

#[cfg(test)]
mod medir {
    use super::*;

    /// `cargo test --release medir_listado -- --ignored --nocapture` (con
    /// EXPLORADOR_LISTAR=carpeta).
    #[test]
    #[ignore]
    fn medir_listado() {
        let Some(dir) = std::env::var_os("EXPLORADOR_LISTAR") else { return };
        let dir = std::path::PathBuf::from(dir);
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let mut n = 0;
            for_each_raw(&dir, |_| {
                n += 1;
                true
            })
            .unwrap();
            let raw = t.elapsed();
            let c = AtomicBool::new(false);
            let t = std::time::Instant::now();
            let m = list_dir_find(&dir, 1500, &c, &mut |_| {}).unwrap();
            let old = t.elapsed();
            let t = std::time::Instant::now();
            let k = list_dir(&dir, 1500, &c, &mut |_| {}).unwrap();
            println!("{n} {m} {k}: FindNextFile {raw:?}, antes {old:?}, list_dir {:?}", t.elapsed());
        }
    }
}
