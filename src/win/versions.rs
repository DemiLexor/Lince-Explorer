//! Versiones anteriores de un archivo, de las copias que Windows ya guarda: el Historial de
//! archivos (en otro disco o en la red) y las instantáneas de volumen (puntos de restauración y
//! copias de seguridad de Windows). Solo se leen; restaurar copia una encima del archivo.
//!
//! Todo bloqueante: llamar desde un hilo de trabajo.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    FileHistory,
    Snapshot,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::FileHistory => "Historial de archivos",
            Source::Snapshot => "Instantánea de Windows",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Version {
    /// Dónde está la copia (se puede abrir y copiar como cualquier archivo).
    pub path: PathBuf,
    /// Cuándo se guardó esa versión (ms desde 1970; en las instantáneas, cuándo se modificó).
    pub when_ms: i64,
    pub size: u64,
    pub source: Source,
}

/// Todas las versiones guardadas de `file`, de la más nueva a la más vieja, sin repetidas (misma
/// fecha y tamaño que otra, o que el archivo tal como está ahora).
pub fn list(file: &Path) -> Vec<Version> {
    let mut out = file_history(file);
    out.extend(snapshots(file));
    out.sort_by(|a, b| b.when_ms.cmp(&a.when_ms).then((a.source as u8).cmp(&(b.source as u8))));
    let now = std::fs::metadata(file).ok().map(|m| (mtime_ms(&m), m.len()));
    let mut seen = std::collections::HashSet::new();
    // Dos copias con la misma fecha de modificación y tamaño son la misma versión.
    out.retain(|v| {
        let key = (v.when_ms / 2000, v.size);
        (v.source == Source::FileHistory || now.is_none_or(|(t, s)| (t / 2000, s) != key)) && seen.insert(key)
    });
    out
}

fn mtime_ms(m: &std::fs::Metadata) -> i64 {
    m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64)
}

/// ¿Hay algo de donde sacar versiones? (Para explicar por qué no sale ninguna.)
pub fn any_source() -> bool {
    !fh_data_roots().is_empty() || !shadow_roots().is_empty()
}

// --- Historial de archivos ---

/// Las carpetas `Data` del Historial de archivos de este usuario y equipo: la del destino que
/// dice su configuración y, por si acaso, la de cualquier unidad que tenga una.
fn fh_data_roots() -> Vec<PathBuf> {
    let user = std::env::var("USERNAME").unwrap_or_default();
    let pc = std::env::var("COMPUTERNAME").unwrap_or_default();
    let mut bases: Vec<PathBuf> = Vec::new();
    if let Some(local) = dirs::data_local_dir() {
        let cfg = local.join(r"Microsoft\Windows\FileHistory\Configuration");
        for name in ["Config1.xml", "Config2.xml"] {
            let Ok(bytes) = std::fs::read(cfg.join(name)) else { continue };
            let text = decode(&bytes);
            for tag in ["TargetUrl", "TargetPath"] {
                if let Some(v) = between(&text, &format!("<{tag}>"), &format!("</{tag}>")) {
                    bases.push(PathBuf::from(v.trim()));
                }
            }
        }
    }
    for l in b'A'..=b'Z' {
        let root = PathBuf::from(format!("{}:\\", l as char));
        if root.join("FileHistory").is_dir() {
            bases.push(root);
        }
    }
    let mut out = Vec::new();
    for b in bases {
        for c in [b.join("Data"), b.join("FileHistory").join(&user).join(&pc).join("Data"), b.join(&user).join(&pc).join("Data")] {
            if c.is_dir() && !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

/// Los XML de configuración vienen en UTF-16 (con BOM) o UTF-8.
fn decode(b: &[u8]) -> String {
    if b.len() >= 2 && b[0] == 0xFF && b[1] == 0xFE {
        let w: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&w)
    } else {
        String::from_utf8_lossy(b).into_owned()
    }
}

fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let i = s.find(a)? + a.len();
    let j = s[i..].find(b)? + i;
    Some(&s[i..j])
}

/// `C:\Users\x\a.docx` se guarda como `Data\C\Users\x\a (2026_01_02 10_20_30 UTC).docx`.
fn file_history(file: &Path) -> Vec<Version> {
    let Some(rel) = drive_relative(file) else { return Vec::new() };
    let (Some(name), Some(parent)) = (file.file_name().map(|n| n.to_string_lossy().into_owned()), rel.parent()) else { return Vec::new() };
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name.as_str(), ""),
    };
    let mut out = Vec::new();
    for data in fh_data_roots() {
        let Ok(rd) = std::fs::read_dir(data.join(parent)) else { continue };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let Some(when) = fh_stamp(&n, stem, ext) else { continue };
            let size = e.metadata().map_or(0, |m| m.len());
            out.push(Version { path: e.path(), when_ms: when, size, source: Source::FileHistory });
        }
    }
    out
}

/// La fecha de una copia del Historial («a (2026_01_02 10_20_30 UTC).docx»), si es de `stem`+`ext`.
fn fh_stamp(name: &str, stem: &str, ext: &str) -> Option<i64> {
    let lower = name.to_lowercase();
    let rest = lower.strip_prefix(&format!("{} (", stem.to_lowercase()))?;
    let stamp = rest.strip_suffix(&format!(" utc){}", ext.to_lowercase()))?;
    let t = chrono::NaiveDateTime::parse_from_str(stamp, "%Y_%m_%d %H_%M_%S").ok()?;
    Some(t.and_utc().timestamp_millis())
}

/// `C:\Users\x\a.txt` → `C\Users\x\a.txt` (la letra de la unidad como primera carpeta).
fn drive_relative(file: &Path) -> Option<PathBuf> {
    let s = file.to_string_lossy();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
    let b = s.as_bytes();
    (b.len() > 3 && b[1] == b':' && b[2] == b'\\').then(|| PathBuf::from(format!("{}\\{}", &s[..1].to_uppercase(), &s[3..])))
}

// --- Instantáneas de volumen ---

/// Las instantáneas que hay ahora (`\\?\GLOBALROOT\Device\HarddiskVolumeShadowCopyN\`) con el
/// número de serie del volumen del que son copia (es el mismo que el del original).
fn shadow_roots() -> Vec<(PathBuf, u32)> {
    let mut out = Vec::new();
    let mut misses = 0;
    // Los números no se reutilizan: al borrarse las viejas quedan huecos al principio.
    for n in 1..=2048u32 {
        let root = PathBuf::from(format!(r"\\?\GLOBALROOT\Device\HarddiskVolumeShadowCopy{n}\"));
        match serial(&root) {
            Some(s) => {
                out.push((root, s));
                misses = 0;
            }
            None => {
                misses += 1;
                if misses > 256 && !out.is_empty() {
                    break;
                }
            }
        }
    }
    out
}

fn serial(root: &Path) -> Option<u32> {
    use windows::Win32::Storage::FileSystem::GetVolumeInformationW;
    use windows::core::PCWSTR;
    let w = super::wide::wide(root.as_os_str());
    let mut s = 0u32;
    unsafe { GetVolumeInformationW(PCWSTR(w.as_ptr()), None, Some(&mut s), None, None, None).ok().map(|_| s) }
}

fn snapshots(file: &Path) -> Vec<Version> {
    let s = file.to_string_lossy();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
    if s.len() < 4 || s.as_bytes()[1] != b':' {
        return Vec::new();
    }
    let Some(vol) = serial(Path::new(&s[..3])) else { return Vec::new() };
    let rest = &s[3..];
    shadow_roots()
        .into_iter()
        .filter(|(_, ser)| *ser == vol)
        .filter_map(|(root, _)| {
            let p = root.join(rest);
            let m = std::fs::metadata(&p).ok().filter(|m| m.is_file())?;
            Some(Version { path: p, when_ms: mtime_ms(&m), size: m.len(), source: Source::Snapshot })
        })
        .collect()
}

/// Pone la versión `v` en lugar de `file`. Lo que había se manda antes a la Papelera (se puede
/// recuperar de ahí).
pub fn restore(v: &Version, file: &Path) -> Result<(), String> {
    let tmp = file.with_file_name(format!(".{}.restaurando", file.file_name().unwrap_or_default().to_string_lossy()));
    std::fs::copy(&v.path, &tmp).map_err(|e| format!("No se pudo leer la versión: {e}"))?;
    if file.exists()
        && let Err(e) = super::shell::recycle(&[file.to_path_buf()])
    {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, file).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("No se pudo restaurar: {e}")
    })
}

/// Guarda una copia de la versión junto al archivo: «informe (12-03-2026 10.20).docx».
pub fn save_copy(v: &Version, file: &Path) -> Result<PathBuf, String> {
    let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name.as_str(), ""),
    };
    let when = chrono::DateTime::from_timestamp_millis(v.when_ms).map(|t| t.with_timezone(&chrono::Local).format("%d-%m-%Y %H.%M").to_string()).unwrap_or_default();
    let dest = crate::archive::free_name(&file.with_file_name(format!("{stem} ({when}){ext}")));
    std::fs::copy(&v.path, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(drive_relative(Path::new(r"C:\Users\x\a.txt")).unwrap(), PathBuf::from(r"C\Users\x\a.txt"));
        assert!(drive_relative(Path::new(r"\\server\share\a.txt")).is_none());
        let t = fh_stamp("Informe Final (2026_01_02 10_20_30 UTC).docx", "informe final", ".DOCX").unwrap();
        assert_eq!(chrono::DateTime::from_timestamp_millis(t).unwrap().format("%Y-%m-%d %H:%M:%S").to_string(), "2026-01-02 10:20:30");
        assert!(fh_stamp("Informe (2026_01_02 10_20_30 UTC).pdf", "Informe", ".docx").is_none());
        assert!(fh_stamp("Otro (2026_01_02 10_20_30 UTC).docx", "Informe", ".docx").is_none());
        assert!(fh_stamp("Makefile (2026_01_02 10_20_30 UTC)", "Makefile", "").is_some());
    }

    /// Una copia del Historial de archivos falsa en una unidad de pruebas no es posible sin tocar
    /// la configuración del sistema; esto comprueba al menos el recorrido y restaurar/guardar copia.
    #[test]
    fn restore_and_copy() {
        let d = std::env::temp_dir().join(format!("exr-versiones-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let old = d.join("vieja.txt");
        std::fs::write(&old, "antes").unwrap();
        let file = d.join("nota.txt");
        std::fs::write(&file, "ahora").unwrap();
        let v = Version { path: old, when_ms: 1_767_349_230_000, size: 5, source: Source::FileHistory };
        let copy = save_copy(&v, &file).unwrap();
        assert!(copy.file_name().unwrap().to_string_lossy().starts_with("nota ("));
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "antes");
        // Con el archivo presente iría a la Papelera de verdad: en la prueba, sin él.
        std::fs::remove_file(&file).unwrap();
        restore(&v, &file).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "antes");
        let _ = list(&file);
        let _ = std::fs::remove_dir_all(&d);
    }
}
