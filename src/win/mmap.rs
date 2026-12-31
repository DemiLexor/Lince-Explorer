//! Archivos proyectados en memoria (solo lectura): las páginas vienen del archivo y el sistema las
//! comparte y descarta cuando quiere, así que no cuentan como memoria privada del proceso.

use std::path::Path;

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_GENERIC_READ, FILE_SHARE_READ, GetFileSizeEx, OPEN_EXISTING};
use windows::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_READ, MapViewOfFile, PAGE_READONLY};
use windows::core::PCWSTR;

use super::wide::wide;

/// Proyecta `path` entero y lo deja así para siempre (para datos que viven lo que la aplicación,
/// como las fuentes).
pub fn map_forever(path: &Path) -> Option<&'static [u8]> {
    let name = wide(path);
    unsafe {
        let file = CreateFileW(PCWSTR(name.as_ptr()), FILE_GENERIC_READ.0, FILE_SHARE_READ, None, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None).ok()?;
        let mut size = 0i64;
        let sized = GetFileSizeEx(file, &mut size).is_ok();
        let mapping = if sized && size > 0 { CreateFileMappingW(file, None, PAGE_READONLY, 0, 0, PCWSTR::null()).ok() } else { None };
        let _ = CloseHandle(file);
        let mapping = mapping?;
        let view = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, 0);
        // La vista mantiene viva la proyección aunque se cierre su asa.
        let _ = CloseHandle(mapping);
        if view.Value.is_null() {
            return None;
        }
        Some(std::slice::from_raw_parts(view.Value as *const u8, size as usize))
    }
}
