//! Papelera propia, compatible con la de Windows: mandar algo a la Papelera es cambiarle el nombre
//! dentro de `X:\$Recycle.Bin\<SID>` (instantáneo, sin copiar nada) y dejar al lado su ficha
//! `$I…` con la ruta original, el tamaño y la fecha. Es el mismo formato que usa Windows (versión
//! 2), así que la Papelera del escritorio lo ve, lo restaura y lo vacía igual.
//!
//! - `$RXXXXXX.ext`: el archivo o carpeta tal cual.
//! - `$IXXXXXX.ext`: 8 bytes de versión (2), 8 de tamaño, 8 de fecha (FILETIME), 4 con la longitud
//!   de la ruta en caracteres (con el nulo) y la ruta en UTF-16.
//!
//! Si algo no se puede hacer así (otra unidad sin Papelera, red, permisos), quien llama usa el
//! motor de Windows.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Algo que está en la Papelera.
#[derive(Clone, Debug, PartialEq)]
pub struct Trashed {
    /// Dónde estaba.
    pub original: PathBuf,
    /// El `$R…` con el contenido.
    pub data: PathBuf,
    /// La ficha `$I…`.
    pub info: PathBuf,
    pub size: u64,
    /// Cuándo se borró (ms desde 1970).
    pub deleted: i64,
    pub is_dir: bool,
}

/// El SID del usuario como texto («S-1-5-21-…»): el nombre de su carpeta en `$Recycle.Bin`.
pub fn user_sid() -> Option<String> {
    static SID: OnceLock<Option<String>> = OnceLock::new();
    SID.get_or_init(|| unsafe {
        use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
        use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
        use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
        use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        let mut tok = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tok).ok()?;
        let mut need = 0u32;
        let _ = GetTokenInformation(tok, TokenUser, None, 0, &mut need);
        let mut buf = vec![0u64; (need as usize).div_ceil(8).max(8)];
        let r = GetTokenInformation(tok, TokenUser, Some(buf.as_mut_ptr() as *mut _), (buf.len() * 8) as u32, &mut need);
        let _ = CloseHandle(tok);
        r.ok()?;
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut s = windows::core::PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut s).ok()?;
        let out = s.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(s.0 as _)));
        out
    })
    .clone()
}

/// La raíz de la unidad de `p` («C:\»), si es una unidad con letra.
fn drive_root(p: &Path) -> Option<PathBuf> {
    let s = p.to_str()?;
    let b = s.as_bytes();
    (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':').then(|| PathBuf::from(format!("{}:\\", (b[0] as char).to_ascii_uppercase())))
}

/// La carpeta de la Papelera de este usuario en la unidad de `p`, si existe (la crea Windows).
pub fn bin_dir(p: &Path) -> Option<PathBuf> {
    let d = drive_root(p)?.join("$Recycle.Bin").join(user_sid()?);
    d.is_dir().then_some(d)
}

fn now_filetime() -> i64 {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    (ms + 11_644_473_600_000) * 10_000
}

fn random_tag() -> String {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut b = [0u8; 6];
    let _ = getrandom::fill(&mut b);
    b.iter().map(|x| ABC[*x as usize % ABC.len()] as char).collect()
}

fn info_bytes(original: &Path, size: u64, filetime: i64) -> Vec<u16> {
    // Se escribe como bytes; se construye en u16 por comodidad y se convierte al final.
    let path: Vec<u16> = original.as_os_str().to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
    let mut out: Vec<u16> = Vec::with_capacity(14 + path.len());
    for v in [2u64, size, filetime as u64] {
        for k in 0..4 {
            out.push((v >> (16 * k)) as u16);
        }
    }
    out.push(path.len() as u16);
    out.push((path.len() >> 16) as u16);
    out.extend(path);
    out
}

fn write_info(info: &Path, original: &Path, size: u64, filetime: i64) -> std::io::Result<()> {
    let words = info_bytes(original, size, filetime);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    std::fs::write(info, bytes)
}

/// Corrige el tamaño en la ficha de algo que sigue en la Papelera. Sin crearla: si mientras se
/// medía se restauró (deshacer justo después de borrar), la ficha ya no está y no debe volver,
/// que quedaría huérfana en la Papelera.
fn update_info(t: &Trashed, size: u64) -> std::io::Result<()> {
    use std::io::Write;
    if !t.data.exists() {
        return Ok(());
    }
    let words = info_bytes(&t.original, size, (t.deleted + 11_644_473_600_000) * 10_000);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut f = std::fs::OpenOptions::new().write(true).open(&t.info)?;
    f.write_all(&bytes)
}

/// Lee una ficha `$I…`.
fn read_info(info: &Path) -> Option<(PathBuf, u64, i64)> {
    let b = std::fs::read(info).ok()?;
    if b.len() < 24 {
        return None;
    }
    let u64_at = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
    let (ver, size, ft) = (u64_at(0), u64_at(8), u64_at(16) as i64);
    let words: Vec<u16> = match ver {
        2 if b.len() >= 28 => {
            let n = u32::from_le_bytes(b[24..28].try_into().unwrap()) as usize;
            b[28..].chunks_exact(2).take(n).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()
        }
        // Versión 1 (Vista a 8.1): ruta fija de 260 caracteres.
        1 => b[24..].chunks_exact(2).take(260).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(),
        _ => return None,
    };
    let end = words.iter().position(|&w| w == 0).unwrap_or(words.len());
    let ms = ft / 10_000 - 11_644_473_600_000;
    Some((PathBuf::from(String::from_utf16_lossy(&words[..end])), size, ms))
}

/// Manda `paths` a la Papelera. Devuelve lo que se mandó y lo que no se pudo (para el motor de
/// Windows). Las carpetas se anotan con tamaño 0 y se corrigen después en un hilo aparte (contar
/// sus archivos es lo único lento y no hace esperar a nadie).
pub fn recycle(paths: &[PathBuf]) -> (Vec<Trashed>, Vec<PathBuf>) {
    let mut done = Vec::new();
    let mut rest = Vec::new();
    let ft = now_filetime();
    for p in paths {
        let Some(bin) = bin_dir(p) else {
            rest.push(p.clone());
            continue;
        };
        let Ok(meta) = std::fs::symlink_metadata(p) else {
            rest.push(p.clone());
            continue;
        };
        let is_dir = meta.is_dir();
        let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
        let tag = (0..8).map(|_| random_tag()).find(|t| !bin.join(format!("$R{t}{ext}")).exists() && !bin.join(format!("$I{t}{ext}")).exists());
        let Some(tag) = tag else {
            rest.push(p.clone());
            continue;
        };
        let data = bin.join(format!("$R{tag}{ext}"));
        let info = bin.join(format!("$I{tag}{ext}"));
        let size = if is_dir { 0 } else { meta.len() };
        if write_info(&info, p, size, ft).is_err() {
            rest.push(p.clone());
            continue;
        }
        match std::fs::rename(p, &data) {
            Ok(()) => done.push(Trashed { original: p.clone(), data, info, size, deleted: ft / 10_000 - 11_644_473_600_000, is_dir }),
            Err(_) => {
                let _ = std::fs::remove_file(&info);
                rest.push(p.clone());
            }
        }
    }
    if !done.is_empty() {
        // Avisar al Explorador y corregir el tamaño de las carpetas, sin hacer esperar a nadie.
        let all = done.clone();
        let dirs: Vec<Trashed> = done.iter().filter(|t| t.is_dir).cloned().collect();
        {
            std::thread::spawn(move || {
                notify(&all, true);
                for t in dirs {
                    let size = dir_size(&t.data);
                    let _ = update_info(&t, size);
                }
            });
        }
    }
    (done, rest)
}

fn dir_size(p: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        let _ = crate::win::listing::for_each_raw(&d, |e| {
            let len = e.cFileName.iter().position(|&x| x == 0).unwrap_or(260);
            if e.dwFileAttributes & 0x10 != 0 {
                if e.dwFileAttributes & 0x400 == 0 {
                    stack.push(d.join(String::from_utf16_lossy(&e.cFileName[..len])));
                }
            } else {
                total += ((e.nFileSizeHigh as u64) << 32) | e.nFileSizeLow as u64;
            }
            true
        });
    }
    total
}

/// Vuelve a dejar cada cosa donde estaba (si ese sitio sigue libre).
pub fn restore(items: &[Trashed]) -> Result<(), String> {
    let mut errs = Vec::new();
    for t in items {
        if t.original.exists() {
            errs.push(format!("«{}» ya existe", t.original.display()));
            continue;
        }
        if let Some(parent) = t.original.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::rename(&t.data, &t.original) {
            Ok(()) => {
                let _ = std::fs::remove_file(&t.info);
            }
            Err(e) => errs.push(format!("{}: {e}", t.original.display())),
        }
    }
    notify(items, false);
    if errs.is_empty() { Ok(()) } else { Err(errs.join("; ")) }
}

/// Rehacer: vuelve a mandar a la Papelera lo que se restauró, con las mismas fichas.
pub fn retrash(items: &[Trashed]) -> Result<(), String> {
    let mut errs = Vec::new();
    for t in items {
        let ft = (t.deleted + 11_644_473_600_000) * 10_000;
        if let Err(e) = write_info(&t.info, &t.original, t.size, ft).and_then(|_| std::fs::rename(&t.original, &t.data)) {
            let _ = std::fs::remove_file(&t.info);
            errs.push(format!("{}: {e}", t.original.display()));
        }
    }
    notify(items, true);
    if errs.is_empty() { Ok(()) } else { Err(errs.join("; ")) }
}

/// Cómo va un borrado para siempre (lo lee la ventana en cada fotograma).
#[derive(Default)]
pub struct Purge {
    /// Elementos de la Papelera ya borrados del todo.
    pub done: std::sync::atomic::AtomicUsize,
    /// Archivos borrados (también los de dentro de las carpetas) y sus bytes.
    pub files: std::sync::atomic::AtomicU64,
    pub bytes: std::sync::atomic::AtomicU64,
    /// Lo que se está borrando ahora.
    pub current: std::sync::Mutex<String>,
    /// Los `$R…` ya borrados, para quitarlos de la lista al momento (la ventana los recoge).
    pub gone: std::sync::Mutex<Vec<PathBuf>>,
    pub cancel: std::sync::atomic::AtomicBool,
}

/// Como [`purge`], contando por dónde va en `p` y parando si se cancela. Devuelve cuántos
/// elementos quedaron borrados.
pub fn purge_with(items: &[Trashed], p: &Purge) -> Result<usize, String> {
    use std::sync::atomic::Ordering;
    let mut errs = Vec::new();
    let mut done = Vec::new();
    for t in items {
        if p.cancel.load(Ordering::Relaxed) {
            break;
        }
        *p.current.lock().unwrap() = t.original.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let r = if t.is_dir { delete_tree(&t.data, p) } else { delete_file(&t.data, t.size, p) };
        match r {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => break,
            Err(e) => {
                errs.push(format!("{}: {e}", t.original.display()));
                continue;
            }
        }
        let _ = std::fs::remove_file(&t.info);
        p.gone.lock().unwrap().push(t.data.clone());
        p.done.fetch_add(1, Ordering::Relaxed);
        done.push(t.clone());
    }
    notify(&done, false);
    if errs.is_empty() {
        Ok(done.len())
    } else {
        let more = if errs.len() > 3 { format!(" (y {} más)", errs.len() - 3) } else { String::new() };
        errs.truncate(3);
        Err(format!("{}{more}", errs.join("; ")))
    }
}

fn delete_file(path: &Path, size: u64, p: &Purge) -> std::io::Result<()> {
    use std::sync::atomic::Ordering;
    let r = std::fs::remove_file(path).or_else(|e| {
        // Los de solo lectura: se les quita la marca y otra vez.
        if e.kind() == std::io::ErrorKind::PermissionDenied
            && let Ok(m) = std::fs::symlink_metadata(path)
            && m.permissions().readonly()
        {
            let mut perm = m.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            std::fs::set_permissions(path, perm)?;
            return std::fs::remove_file(path);
        }
        Err(e)
    });
    if r.is_ok() {
        p.files.fetch_add(1, Ordering::Relaxed);
        p.bytes.fetch_add(size, Ordering::Relaxed);
    }
    r
}

/// Borra una carpeta entera archivo a archivo (para contar y poder cancelar). Los enlaces y
/// uniones se quitan sin entrar en ellos.
fn delete_tree(dir: &Path, p: &Purge) -> std::io::Result<()> {
    use std::sync::atomic::Ordering;
    for e in std::fs::read_dir(dir)? {
        if p.cancel.load(Ordering::Relaxed) {
            return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "cancelado"));
        }
        let e = e?;
        let path = e.path();
        let ft = e.file_type()?;
        if ft.is_symlink() {
            // Un enlace a carpeta se quita como carpeta (vacía), sin tocar a dónde apunta.
            let _ = std::fs::remove_dir(&path).or_else(|_| std::fs::remove_file(&path));
        } else if ft.is_dir() {
            delete_tree(&path, p)?;
        } else {
            let size = e.metadata().map(|m| m.len()).unwrap_or(0);
            match delete_file(&path, size, p) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
    }
    std::fs::remove_dir(dir).or_else(|e| {
        if let Ok(m) = std::fs::symlink_metadata(dir)
            && m.permissions().readonly()
        {
            let mut perm = m.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            std::fs::set_permissions(dir, perm)?;
            return std::fs::remove_dir(dir);
        }
        Err(e)
    })
}

/// Todo lo que hay en la Papelera de este usuario, en todas las unidades.
pub fn list() -> Vec<Trashed> {
    let mut out = Vec::new();
    for d in crate::win::drives::list() {
        let Some(bin) = bin_dir(&d.root) else { continue };
        let Ok(rd) = std::fs::read_dir(&bin) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(rest) = name.strip_prefix("$I") else { continue };
            let data = bin.join(format!("$R{rest}"));
            let Ok(meta) = std::fs::symlink_metadata(&data) else { continue };
            if let Some((original, size, deleted)) = read_info(&e.path()) {
                out.push(Trashed { original, data, info: e.path(), size, deleted, is_dir: meta.is_dir() });
            }
        }
    }
    out.sort_by_key(|t| std::cmp::Reverse(t.deleted));
    out
}

/// Vacía la Papelera entera (todas las unidades), con el motor de Windows.
pub fn empty_all() -> Result<(), String> {
    use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
    // SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND
    unsafe { SHEmptyRecycleBinW(None, windows::core::PCWSTR::null(), 0x1 | 0x2 | 0x4) }.map_err(|e| e.message())
}

/// Avisa al Explorador (y al icono de la Papelera del escritorio) de lo que cambió.
fn notify(items: &[Trashed], deleted: bool) {
    use windows::Win32::UI::Shell::{SHCNE_CREATE, SHCNE_DELETE, SHCNE_MKDIR, SHCNE_RMDIR, SHCNE_UPDATEDIR, SHCNF_PATHW, SHChangeNotify};
    let mut bins = std::collections::HashSet::new();
    for t in items {
        let w = super::wide::wide(&t.original);
        let ev = match (deleted, t.is_dir) {
            (true, true) => SHCNE_RMDIR,
            (true, false) => SHCNE_DELETE,
            (false, true) => SHCNE_MKDIR,
            (false, false) => SHCNE_CREATE,
        };
        unsafe { SHChangeNotify(ev, SHCNF_PATHW, Some(w.as_ptr() as *const _), None) };
        if let Some(b) = t.data.parent() {
            bins.insert(b.to_path_buf());
        }
    }
    for b in bins {
        let w = super::wide::wide(&b);
        unsafe { SHChangeNotify(SHCNE_UPDATEDIR, SHCNF_PATHW, Some(w.as_ptr() as *const _), None) };
    }
    // El icono de la Papelera del escritorio (llena o vacía) se entera por esta misma vía.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_roundtrip() {
        let d = std::env::temp_dir().join(format!("exr-papelera-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("$Iprueba.txt");
        write_info(&f, Path::new(r"C:\Users\x\ñandú.txt"), 1234, now_filetime()).unwrap();
        let (p, size, ms) = read_info(&f).unwrap();
        assert_eq!(p, PathBuf::from(r"C:\Users\x\ñandú.txt"));
        assert_eq!(size, 1234);
        assert!((ms - std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64).abs() < 5000);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Manda 20.000 archivos (en una carpeta) a la Papelera de verdad, mide y los restaura.
    #[test]
    #[ignore]
    fn papelera_real() {
        let base = std::env::temp_dir().join(format!("exr-papelera-real-{}", std::process::id()));
        let dir = base.join("veinte mil");
        std::fs::create_dir_all(&dir).unwrap();
        for k in 0..20_000 {
            std::fs::write(dir.join(format!("f{k}.txt")), b"x").unwrap();
        }
        let suelto = base.join("suelto.txt");
        std::fs::write(&suelto, b"hola").unwrap();
        let t = std::time::Instant::now();
        let _ = user_sid();
        eprintln!("sid: {:?}", t.elapsed());
        let t = std::time::Instant::now();
        let (done, rest) = recycle(&[dir.clone(), suelto.clone()]);
        let took = t.elapsed();
        eprintln!("a la Papelera: {took:?}");
        assert!(rest.is_empty(), "{rest:?}");
        assert!(!dir.exists() && !suelto.exists());
        assert!(list().iter().any(|t| t.original == suelto));
        restore(&done).unwrap();
        assert!(dir.join("f19999.txt").exists() && suelto.exists());
        // Lo mismo con el motor de Windows, para comparar; luego se borra de la Papelera.
        let t = std::time::Instant::now();
        crate::win::shell::recycle(std::slice::from_ref(&dir)).unwrap();
        eprintln!("motor de Windows: {:?}", t.elapsed());
        let theirs: Vec<Trashed> = list().into_iter().filter(|t| t.original == dir).collect();
        assert_eq!(theirs.len(), 1, "la Papelera de Windows usa el mismo formato");
        purge_with(&theirs, &Purge::default()).unwrap();
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod medir {
    /// 20.000 archivos en 100 subcarpetas, bajo
    /// `%LOCALAPPDATA%`; al acabar solo se borra de la Papelera lo que metió esta prueba.
    #[test]
    #[ignore]
    fn papelera_20000() {
        let base = dirs::data_local_dir().unwrap().join(format!("exr-papelera-{}", std::process::id()));
        let dir = base.join("veinte mil");
        for i in 0..20_000 {
            let sub = dir.join(format!("d{:03}", i % 100));
            if i < 100 {
                std::fs::create_dir_all(&sub).unwrap();
            }
            std::fs::write(sub.join(format!("f{i:05}.txt")), [b'x'; 300]).unwrap();
        }
        let mut times = Vec::new();
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let (done, rest) = super::recycle(std::slice::from_ref(&dir));
            times.push(t.elapsed());
            assert!(rest.is_empty() && !dir.exists());
            super::restore(&done).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        eprintln!("PAPELERA {times:?}");
        // Deshacer en seguida no deja fichas huérfanas (el hilo que corrige el tamaño no las rehace).
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let bin = super::bin_dir(&dir).unwrap();
        let orphans: Vec<_> = std::fs::read_dir(&bin)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("$I"))
            .filter(|e| super::read_info(&e.path()).is_some_and(|(p, _, _)| p.starts_with(&base)))
            .map(|e| e.path())
            .collect();
        for o in &orphans {
            let _ = std::fs::remove_file(o);
        }
        assert!(orphans.is_empty(), "fichas huérfanas: {orphans:?}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    #[ignore]
    fn pasos_papelera() {
        use std::time::Instant;
        let base = std::env::temp_dir().join(format!("exr-pasos-{}", std::process::id()));
        let dir = base.join("veinte mil");
        std::fs::create_dir_all(&dir).unwrap();
        for k in 0..20_000 {
            std::fs::write(dir.join(format!("f{k}.txt")), b"x").unwrap();
        }
        let bin = super::bin_dir(&dir).unwrap();
        let t = Instant::now();
        let _ = std::fs::symlink_metadata(&dir);
        eprintln!("meta {:?}", t.elapsed());
        let t = Instant::now();
        let _ = bin.join("$RZZZZZZ").exists();
        eprintln!("exists {:?}", t.elapsed());
        let t = Instant::now();
        super::write_info(&bin.join("$IPRUEBA"), &dir, 0, super::now_filetime()).unwrap();
        eprintln!("info {:?}", t.elapsed());
        let t = Instant::now();
        std::fs::rename(&dir, bin.join("$RPRUEBA")).unwrap();
        eprintln!("rename a la papelera {:?}", t.elapsed());
        let t = Instant::now();
        std::fs::rename(bin.join("$RPRUEBA"), &dir).unwrap();
        eprintln!("rename de vuelta {:?}", t.elapsed());
        for flags in [0u32, 2 /*COPY_ALLOWED*/, 8 /*WRITE_THROUGH*/] {
            let a = crate::win::wide::wide(&dir);
            let b = crate::win::wide::wide(bin.join("$RMOVEX"));
            let t = Instant::now();
            unsafe { windows::Win32::Storage::FileSystem::MoveFileExW(windows::core::PCWSTR(a.as_ptr()), windows::core::PCWSTR(b.as_ptr()), windows::Win32::Storage::FileSystem::MOVE_FILE_FLAGS(flags)).unwrap() };
            eprintln!("MoveFileExW({flags}) a la papelera {:?}", t.elapsed());
            let t = Instant::now();
            unsafe { windows::Win32::Storage::FileSystem::MoveFileExW(windows::core::PCWSTR(b.as_ptr()), windows::core::PCWSTR(a.as_ptr()), windows::Win32::Storage::FileSystem::MOVE_FILE_FLAGS(flags)).unwrap() };
            eprintln!("  y de vuelta {:?}", t.elapsed());
        }
        let t = Instant::now();
        std::fs::rename(&dir, base.join("otro")).unwrap();
        eprintln!("rename en la misma carpeta {:?}", t.elapsed());
        std::fs::create_dir_all(base.join("sub")).unwrap();
        let t = Instant::now();
        std::fs::rename(base.join("otro"), base.join("sub").join("otro")).unwrap();
        eprintln!("rename a otra carpeta normal {:?}", t.elapsed());
        let t = Instant::now();
        std::fs::rename(base.join("sub").join("otro"), base.join("otro")).unwrap();
        eprintln!("y de vuelta {:?}", t.elapsed());
        // Con 20 subcarpetas de 1.000: ¿depende de los archivos de dentro o de algo más?
        let vacia = base.join("vacia");
        std::fs::create_dir_all(&vacia).unwrap();
        let t = Instant::now();
        std::fs::rename(&vacia, bin.join("$RVACIA")).unwrap();
        eprintln!("carpeta vacía a la papelera {:?}", t.elapsed());
        let _ = std::fs::remove_dir(bin.join("$RVACIA"));
        let _ = std::fs::remove_file(bin.join("$IPRUEBA"));
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod borrar {
    use super::*;
    use std::sync::atomic::Ordering;

    fn fake(base: &Path, name: &str, files: usize) -> Trashed {
        let data = base.join(format!("$R{name}"));
        for i in 0..files {
            let sub = data.join(format!("d{}", i % 3)).join("hondo");
            std::fs::create_dir_all(&sub).unwrap();
            std::fs::write(sub.join(format!("f{i}.txt")), [b'x'; 10]).unwrap();
        }
        // Uno de solo lectura, que `remove_file` no borra a la primera.
        let ro = data.join("solo-lectura.txt");
        std::fs::write(&ro, b"x").unwrap();
        let mut perm = std::fs::metadata(&ro).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&ro, perm).unwrap();
        let info = base.join(format!("$I{name}"));
        std::fs::write(&info, b"ficha").unwrap();
        Trashed { original: base.join("original").join(name), data, info, size: files as u64 * 10 + 1, deleted: 0, is_dir: true }
    }

    #[test]
    fn purge_counts_and_removes() {
        let base = std::env::temp_dir().join(format!("lince-purga-{}", std::process::id()));
        let items = vec![fake(&base, "uno", 30), fake(&base, "dos", 5)];
        let p = Purge::default();
        assert_eq!(purge_with(&items, &p).unwrap(), 2);
        assert_eq!(p.files.load(Ordering::Relaxed), 37);
        assert_eq!(p.done.load(Ordering::Relaxed), 2);
        assert_eq!(p.gone.lock().unwrap().len(), 2);
        for t in &items {
            assert!(!t.data.exists() && !t.info.exists());
        }
        // Cancelado antes de empezar: no se toca nada.
        let items = vec![fake(&base, "tres", 3)];
        let p = Purge::default();
        p.cancel.store(true, Ordering::Relaxed);
        assert_eq!(purge_with(&items, &p).unwrap(), 0);
        assert!(items[0].data.exists() && items[0].info.exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
