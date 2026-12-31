//! Una entrada de carpeta (archivo o subcarpeta), compacta: 40 bytes + el nombre.

pub const ATTR_HIDDEN: u32 = 0x2;
pub const ATTR_DIRECTORY: u32 = 0x10;
pub const ATTR_REPARSE: u32 = 0x400;

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: Box<str>,
    pub size: u64,
    /// Última modificación, milisegundos desde 1970 (UTC).
    pub modified: i64,
    pub attrs: u32,
}

impl Entry {
    #[inline]
    pub fn is_dir(&self) -> bool {
        self.attrs & ATTR_DIRECTORY != 0
    }
    #[inline]
    pub fn is_hidden(&self) -> bool {
        self.attrs & ATTR_HIDDEN != 0
    }
    /// Extensión en minúsculas (vacía para carpetas o nombres sin punto).
    pub fn ext(&self) -> String {
        if self.is_dir() {
            return String::new();
        }
        ext_of(&self.name)
    }
}

pub fn ext_of(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => name[i + 1..].to_ascii_lowercase(),
        _ => String::new(),
    }
}

/// FILETIME (intervalos de 100 ns desde 1601) a milisegundos Unix.
pub fn filetime_to_unix_ms(ft: u64) -> i64 {
    const EPOCH_DIFF_100NS: i64 = 116_444_736_000_000_000;
    if ft == 0 {
        return 0;
    }
    (ft as i64 - EPOCH_DIFF_100NS) / 10_000
}
