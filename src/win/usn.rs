//! Diario de cambios de NTFS (USN): qué carpetas cambiaron mientras la aplicación estuvo cerrada,
//! sin recorrer la unidad entera. Se usa la lectura sin privilegios
//! (`FSCTL_READ_UNPRIVILEGED_USN_JOURNAL`, Windows 10 1709 o posterior), que no pide ser
//! administrador.
//!
//! Cada registro dice qué archivo cambió (su número de referencia) y en qué carpeta está (el de
//! su padre). Con `OpenFileById` se saca la ruta de esas carpetas y el índice vuelve a listar solo
//! esas. Si algo no cuadra (otro diario, se perdieron registros, demasiados cambios), quien llama
//! recorre la unidad entera como antes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_ID_DESCRIPTOR, FILE_ID_DESCRIPTOR_0, FILE_NAME_NORMALIZED, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, FileIdType, GetFinalPathNameByHandleW, OPEN_EXISTING, OpenFileById,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{FSCTL_QUERY_USN_JOURNAL, FSCTL_READ_UNPRIVILEGED_USN_JOURNAL, READ_USN_JOURNAL_DATA_V1, USN_JOURNAL_DATA_V0};
use windows::core::PCWSTR;

use super::wide::wide;

/// Dónde estaba el diario la última vez.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub journal: u64,
    pub next: i64,
}

struct Volume(HANDLE);
impl Drop for Volume {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn open_volume(root: &Path) -> Option<Volume> {
    // Un asa a la carpeta raíz: el sistema de archivos atiende el diario desde cualquier archivo
    // del volumen, y abrirla no pide privilegios (el volumen entero, «\\.\C:», sí).
    let name = wide(root);
    unsafe {
        CreateFileW(
            PCWSTR(name.as_ptr()),
            FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
        .ok()
        .map(Volume)
    }
}

/// El punto actual del diario de la unidad (`None` si no es NTFS o no hay diario).
pub fn current(root: &Path) -> Option<Mark> {
    let v = open_volume(root)?;
    let mut data = USN_JOURNAL_DATA_V0::default();
    let mut got = 0u32;
    unsafe {
        DeviceIoControl(v.0, FSCTL_QUERY_USN_JOURNAL, None, 0, Some(&mut data as *mut _ as *mut _), std::mem::size_of_val(&data) as u32, Some(&mut got), None).ok()?;
    }
    Some(Mark { journal: data.UsnJournalID, next: data.NextUsn })
}

pub enum Changes {
    /// Las carpetas donde algo cambió (para volver a listarlas).
    Dirs(Vec<PathBuf>),
    /// No se puede saber qué cambió: hay que recorrer la unidad.
    Unknown,
}

/// Qué cambió desde `since`. `limit`: con más carpetas que esto sale más a cuenta recorrer.
pub fn changes_since(root: &Path, since: Mark, limit: usize) -> Changes {
    changes_from(root, since, limit).0
}

/// Como [`changes_since`], y además hasta dónde se leyó el diario: la marca desde la que seguir
/// la próxima vez (para seguir los cambios en vivo sin perder ni repetir registros).
pub fn changes_from(root: &Path, since: Mark, limit: usize) -> (Changes, Mark) {
    let Some(v) = open_volume(root) else { return (Changes::Unknown, since) };
    let Some(now) = current(root) else { return (Changes::Unknown, since) };
    if now.journal != since.journal || since.next > now.next {
        return (Changes::Unknown, since);
    }
    let mut parents: HashSet<u64> = HashSet::new();
    let mut start = since.next;
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let req = READ_USN_JOURNAL_DATA_V1 {
            StartUsn: start,
            ReasonMask: u32::MAX,
            ReturnOnlyOnClose: 0,
            Timeout: 0,
            BytesToWaitFor: 0,
            UsnJournalID: since.journal,
            MinMajorVersion: 2,
            MaxMajorVersion: 3,
        };
        let mut got = 0u32;
        let ok = unsafe {
            DeviceIoControl(v.0, FSCTL_READ_UNPRIVILEGED_USN_JOURNAL, Some(&req as *const _ as *const _), std::mem::size_of_val(&req) as u32, Some(buf.as_mut_ptr() as *mut _), buf.len() as u32, Some(&mut got), None)
        };
        if ok.is_err() {
            // ERROR_JOURNAL_ENTRY_DELETED: se perdieron registros (el diario dio la vuelta).
            return (Changes::Unknown, since);
        }
        let got = got as usize;
        if got < 8 {
            break;
        }
        let next = i64::from_le_bytes(buf[..8].try_into().unwrap());
        let mut off = 8;
        while off + 60 <= got {
            let len = u32::from_le_bytes(buf[off..off + 4].try_into().unwrap()) as usize;
            if len == 0 || off + len > got {
                break;
            }
            let major = u16::from_le_bytes(buf[off + 4..off + 6].try_into().unwrap());
            // V2: referencias de 64 bits; V3: de 128 (en NTFS la parte alta es 0).
            let parent = match major {
                2 => u64::from_le_bytes(buf[off + 16..off + 24].try_into().unwrap()),
                3 => u64::from_le_bytes(buf[off + 24..off + 32].try_into().unwrap()),
                _ => 0,
            };
            if parent != 0 {
                parents.insert(parent);
            }
            off += len;
        }
        if parents.len() > limit {
            return (Changes::Unknown, since);
        }
        if next <= start || next >= now.next {
            start = start.max(next);
            break;
        }
        start = next;
    }
    let mut dirs = Vec::new();
    for frn in parents {
        // Las carpetas que ya no existen no importan: su padre también tiene un registro.
        if let Some(p) = path_of(&v, root, frn) {
            dirs.push(p);
        }
    }
    (Changes::Dirs(dirs), Mark { journal: since.journal, next: start })
}

/// Un archivo que cambió hace poco según el diario.
pub struct Recent {
    pub path: PathBuf,
    pub attrs: u32,
}

/// Los archivos y carpetas que cambiaron desde `since_ms` (milisegundos Unix), según el diario.
/// El segundo valor dice si el diario llega tan atrás (si no, puede faltar algo). `None` si la
/// unidad no tiene diario o hay más de `limit`.
pub fn recent(root: &Path, since_ms: i64, limit: usize) -> Option<(Vec<Recent>, bool)> {
    use std::collections::HashMap;
    const DELETE: u32 = 0x200;
    const RENAME_OLD: u32 = 0x1000;
    let v = open_volume(root)?;
    let mut data = USN_JOURNAL_DATA_V0::default();
    let mut got = 0u32;
    unsafe {
        DeviceIoControl(v.0, FSCTL_QUERY_USN_JOURNAL, None, 0, Some(&mut data as *mut _ as *mut _), std::mem::size_of_val(&data) as u32, Some(&mut got), None).ok()?;
    }
    // FILETIME de `since_ms`.
    let since_ft = (since_ms.max(0) as i128 * 10_000 + 116_444_736_000_000_000) as i64;
    // Último estado de cada archivo: (padre, nombre, atributos, borrado).
    let mut files: HashMap<u64, (u64, String, u32, bool)> = HashMap::new();
    let mut start = data.FirstUsn;
    let mut oldest: Option<i64> = None;
    let mut buf = vec![0u8; 1 << 17];
    loop {
        let req = READ_USN_JOURNAL_DATA_V1 {
            StartUsn: start,
            ReasonMask: u32::MAX,
            ReturnOnlyOnClose: 0,
            Timeout: 0,
            BytesToWaitFor: 0,
            UsnJournalID: data.UsnJournalID,
            MinMajorVersion: 2,
            MaxMajorVersion: 3,
        };
        let mut got = 0u32;
        let ok = unsafe {
            DeviceIoControl(v.0, FSCTL_READ_UNPRIVILEGED_USN_JOURNAL, Some(&req as *const _ as *const _), std::mem::size_of_val(&req) as u32, Some(buf.as_mut_ptr() as *mut _), buf.len() as u32, Some(&mut got), None)
        };
        if ok.is_err() {
            return None;
        }
        let got = got as usize;
        if got < 8 {
            break;
        }
        let next = i64::from_le_bytes(buf[..8].try_into().unwrap());
        let mut off = 8;
        while off + 60 <= got {
            let r = &buf[off..];
            let len = u32::from_le_bytes(r[..4].try_into().unwrap()) as usize;
            if len == 0 || off + len > got {
                break;
            }
            let major = u16::from_le_bytes(r[4..6].try_into().unwrap());
            let u64at = |o: usize| u64::from_le_bytes(r[o..o + 8].try_into().unwrap());
            let u32at = |o: usize| u32::from_le_bytes(r[o..o + 4].try_into().unwrap());
            let u16at = |o: usize| u16::from_le_bytes(r[o..o + 2].try_into().unwrap()) as usize;
            // Posiciones de V2 y de V3 (referencias de 128 bits).
            let (file, parent, ts, reason, attrs, nlen, noff) = match major {
                2 => (u64at(8), u64at(16), u64at(32) as i64, u32at(40), u32at(52), u16at(56), u16at(58)),
                3 => (u64at(8), u64at(24), u64at(48) as i64, u32at(56), u32at(68), u16at(72), u16at(74)),
                _ => {
                    off += len;
                    continue;
                }
            };
            oldest.get_or_insert(ts);
            if ts >= since_ft && noff + nlen <= len && reason & RENAME_OLD == 0 {
                let units: Vec<u16> = r[noff..noff + nlen].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                files.insert(file, (parent, String::from_utf16_lossy(&units), attrs, reason & DELETE != 0));
                if files.len() > limit {
                    return None;
                }
            }
            off += len;
        }
        if next <= start || next >= data.NextUsn {
            break;
        }
        start = next;
    }
    let covered = oldest.is_some_and(|t| t <= since_ft) || data.FirstUsn == 0;
    // La ruta de cada carpeta padre, una vez.
    let mut dirs: HashMap<u64, Option<PathBuf>> = HashMap::new();
    let mut out = Vec::new();
    for (_, (parent, name, attrs, deleted)) in files {
        if deleted {
            continue;
        }
        let dir = dirs.entry(parent).or_insert_with(|| path_of(&v, root, parent));
        if let Some(d) = dir {
            out.push(Recent { path: d.join(name), attrs });
        }
    }
    Some((out, covered))
}

/// El número de serie del volumen y el número de referencia (NTFS) de un archivo o carpeta: no
/// cambian al cambiarle el nombre o moverlo dentro de la misma unidad.
pub fn file_id(p: &Path) -> Option<(u32, u64)> {
    use windows::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle};
    let v = open_volume(p)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(v.0, &mut info).ok()? };
    Some((info.dwVolumeSerialNumber, ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64))
}

/// Dónde está ahora, en la unidad `root`, lo que tenía ese número de referencia. `None` si ya no
/// existe o la unidad no es la misma (otro disco con la misma letra).
pub fn path_of_id(root: &Path, serial: u32, frn: u64) -> Option<PathBuf> {
    use windows::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle};
    let v = open_volume(root)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(v.0, &mut info).ok()? };
    if info.dwVolumeSerialNumber != serial {
        return None;
    }
    path_of(&v, root, frn)
}

/// La ruta de un archivo o carpeta por su número de referencia.
fn path_of(v: &Volume, root: &Path, frn: u64) -> Option<PathBuf> {
    let id = FILE_ID_DESCRIPTOR { dwSize: std::mem::size_of::<FILE_ID_DESCRIPTOR>() as u32, Type: FileIdType, Anonymous: FILE_ID_DESCRIPTOR_0 { FileId: frn as i64 } };
    unsafe {
        let h = OpenFileById(v.0, &id, 0, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, None, FILE_FLAG_BACKUP_SEMANTICS).ok()?;
        let mut buf = vec![0u16; 1024];
        let n = GetFinalPathNameByHandleW(h, &mut buf, FILE_NAME_NORMALIZED) as usize;
        let _ = CloseHandle(h);
        if n == 0 || n > buf.len() {
            return None;
        }
        let s = String::from_utf16_lossy(&buf[..n]);
        // "\\?\C:\Users" → "C:\Users"
        let s = s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
        let p = PathBuf::from(s);
        let r = root.to_str()?.trim_end_matches('\\');
        p.to_str()?.to_lowercase().starts_with(&r.to_lowercase()).then_some(p)
    }
}

#[cfg(test)]
mod manual {
    use super::*;

    /// `cargo test -- --ignored usn_real --nocapture`
    #[test]
    #[ignore]
    fn usn_real() {
        let root = Path::new(r"C:\");
        let v = open_volume(root);
        println!("volumen abierto: {}", v.is_some());
        if let Some(v) = &v {
            let mut data = USN_JOURNAL_DATA_V0::default();
            let mut got = 0u32;
            let r = unsafe { DeviceIoControl(v.0, FSCTL_QUERY_USN_JOURNAL, None, 0, Some(&mut data as *mut _ as *mut _), std::mem::size_of_val(&data) as u32, Some(&mut got), None) };
            println!("consulta: {r:?}");
        }
        let m = current(root).expect("sin diario (¿hace falta ser administrador?)");
        println!("diario {:x}, siguiente {}", m.journal, m.next);
        let dir = std::env::temp_dir().join("exr-usn-prueba");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join(format!("x{}.txt", std::process::id())), "x").unwrap();
        match changes_since(root, m, 5000) {
            Changes::Dirs(d) => {
                println!("{} carpetas cambiadas", d.len());
                for p in d.iter().take(10) {
                    println!("  {}", p.display());
                }
                assert!(d.iter().any(|p| p.to_string_lossy().to_lowercase() == dir.to_string_lossy().to_lowercase()));
            }
            Changes::Unknown => panic!("no se pudo leer el diario"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Seguir el diario en vivo: cada lectura empieza donde acabó la anterior.
    /// `cargo test -- --ignored usn_live --nocapture`
    #[test]
    #[ignore]
    fn usn_live() {
        let root = Path::new(r"C:\");
        let dir = std::env::temp_dir().join(format!("exr-usn-vivo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let same = |p: &PathBuf| p.to_string_lossy().eq_ignore_ascii_case(&dir.to_string_lossy());
        let m0 = current(root).expect("sin diario");
        std::fs::write(dir.join("a.txt"), "a").unwrap();
        let (c1, m1) = changes_from(root, m0, 50_000);
        let Changes::Dirs(d1) = c1 else { panic!("no se pudo leer el diario") };
        assert!(d1.iter().any(same), "falta la carpeta tras crear");
        assert!(m1.next > m0.next);
        // Sin tocar la carpeta, la siguiente lectura no la repite.
        std::thread::sleep(std::time::Duration::from_millis(50));
        let (c2, m2) = changes_from(root, m1, 50_000);
        let Changes::Dirs(d2) = c2 else { panic!() };
        assert!(!d2.iter().any(same), "se repitió un cambio ya leído");
        std::fs::rename(dir.join("a.txt"), dir.join("b.txt")).unwrap();
        let (c3, m3) = changes_from(root, m2, 50_000);
        let Changes::Dirs(d3) = c3 else { panic!() };
        assert!(d3.iter().any(same), "falta la carpeta tras renombrar");
        assert!(m3.next >= m2.next);
        // Otro diario: hay que rehacer.
        assert!(matches!(changes_from(root, Mark { journal: m0.journal ^ 1, next: m0.next }, 10).0, Changes::Unknown));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

// --- Leer la MFT entera (como Everything): necesita ser administrador ---

/// Un archivo o carpeta tal como lo da la MFT: su número, el de su carpeta, nombre y atributos.
pub struct MftRec {
    pub frn: u64,
    pub parent: u64,
    pub name: String,
    pub attrs: u32,
}

/// Todas las entradas de la unidad de `root` leyendo la MFT con `FSCTL_ENUM_USN_DATA`: segundos
/// en vez de minutos. Devuelve también el número de la carpeta raíz.
pub fn read_mft(root: &Path) -> Result<(u64, Vec<MftRec>), String> {
    use windows::Win32::Foundation::GENERIC_READ;
    use windows::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, FILE_FLAGS_AND_ATTRIBUTES, GetFileInformationByHandle};
    use windows::Win32::System::Ioctl::{FSCTL_ENUM_USN_DATA, MFT_ENUM_DATA_V0};

    let letter = root.to_string_lossy().chars().next().filter(|c| c.is_ascii_alphabetic()).ok_or("No es una unidad")?;
    let root_frn = {
        let d = open_volume(root).ok_or("No se puede abrir la raíz")?;
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        unsafe { GetFileInformationByHandle(d.0, &mut info) }.map_err(|e| e.to_string())?;
        ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64
    };
    let name = wide(Path::new(&format!(r"\\.\{letter}:")));
    let v = unsafe {
        CreateFileW(PCWSTR(name.as_ptr()), GENERIC_READ.0, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None)
    }
    .map(Volume)
    .map_err(|e| if e.code().0 as u32 == 0x8007_0005 { "Hace falta permiso de administrador".to_string() } else { e.to_string() })?;
    let mut med = MFT_ENUM_DATA_V0 { StartFileReferenceNumber: 0, LowUsn: 0, HighUsn: i64::MAX };
    let mut buf = vec![0u64; (1 << 20) / 8];
    let mut out = Vec::with_capacity(1 << 20);
    loop {
        let mut got = 0u32;
        let r = unsafe {
            DeviceIoControl(
                v.0,
                FSCTL_ENUM_USN_DATA,
                Some(&med as *const _ as *const _),
                std::mem::size_of_val(&med) as u32,
                Some(buf.as_mut_ptr() as *mut _),
                (buf.len() * 8) as u32,
                Some(&mut got),
                None,
            )
        };
        if let Err(e) = r {
            // ERROR_HANDLE_EOF: no quedan más.
            if e.code().0 as u32 == 0x8007_0026 {
                break;
            }
            return Err(e.to_string());
        }
        if got <= 8 {
            break;
        }
        let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, got as usize) };
        med.StartFileReferenceNumber = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let mut off = 8usize;
        while off + 60 <= bytes.len() {
            let rec = &bytes[off..];
            let len = u32::from_le_bytes(rec[..4].try_into().unwrap()) as usize;
            if len == 0 || off + len > bytes.len() {
                break;
            }
            // USN_RECORD_V2: versión 2; los campos van en posiciones fijas.
            if u16::from_le_bytes([rec[4], rec[5]]) == 2 {
                let frn = u64::from_le_bytes(rec[8..16].try_into().unwrap());
                let parent = u64::from_le_bytes(rec[16..24].try_into().unwrap());
                let attrs = u32::from_le_bytes(rec[52..56].try_into().unwrap());
                let nlen = u16::from_le_bytes([rec[56], rec[57]]) as usize;
                let noff = u16::from_le_bytes([rec[58], rec[59]]) as usize;
                if noff + nlen <= len {
                    let units: Vec<u16> = rec[noff..noff + nlen].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                    out.push(MftRec { frn, parent, name: String::from_utf16_lossy(&units), attrs });
                }
            }
            off += len;
        }
    }
    Ok((root_frn, out))
}
