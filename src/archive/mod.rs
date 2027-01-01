//! Archivos comprimidos como carpetas: ZIP, 7z, RAR, tar (también .tar.gz, .tar.xz, .tar.bz2) e
//! ISO. Se entra en ellos como en una carpeta (solo lectura), se ve su contenido en la vista
//! previa, se extraen enteros o por partes, y se comprime una selección en ZIP.
//!
//! Una ruta como `D:\fotos.zip\2024\enero` es virtual: [`split`] la parte en el archivo
//! (`D:\fotos.zip`) y la ruta de dentro (`2024/enero`). El índice de lo que hay dentro se lee una
//! vez y se guarda en caché mientras el archivo no cambie.
//!
//! Todo bloqueante: llamar desde un hilo de trabajo.

pub mod edit;
mod iso;

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::core::entry::{ATTR_DIRECTORY, Entry};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Zip,
    SevenZ,
    Rar,
    Tar,
    TarGz,
    TarXz,
    TarBz2,
    Iso,
}

/// El tipo de archivo comprimido por el nombre (`.tar.gz` cuenta como uno).
pub fn kind(name: &str) -> Option<Kind> {
    let n = name.to_ascii_lowercase();
    let ends = |s: &str| n.len() > s.len() && n.ends_with(s);
    Some(if ends(".zip") || ends(".cbz") {
        Kind::Zip
    } else if ends(".7z") || ends(VAULT_EXT) {
        Kind::SevenZ
    } else if ends(".rar") || ends(".cbr") {
        Kind::Rar
    } else if ends(".tar") {
        Kind::Tar
    } else if ends(".tar.gz") || ends(".tgz") {
        Kind::TarGz
    } else if ends(".tar.xz") || ends(".txz") {
        Kind::TarXz
    } else if ends(".tar.bz2") || ends(".tbz2") || ends(".tbz") {
        Kind::TarBz2
    } else if ends(".iso") {
        Kind::Iso
    } else {
        return None;
    })
}

/// Una bóveda: un 7z cifrado con AES-256 (también los nombres) con su propia extensión, para que
/// se abra aquí con doble clic y se vea como carpeta protegida. Cualquier programa de 7z la abre
/// con la contraseña, así que nada queda atado al explorador.
pub const VAULT_EXT: &str = ".lvault";

pub fn is_vault(path: &Path) -> bool {
    path.file_name().is_some_and(|n| n.to_string_lossy().to_ascii_lowercase().ends_with(VAULT_EXT))
}

pub fn kind_of(path: &Path) -> Option<Kind> {
    kind(&path.file_name()?.to_string_lossy())
}

/// Un archivo comprimido en el que se puede entrar (por el nombre; no mira el disco).
pub fn is_archive_path(path: &Path) -> bool {
    kind_of(path).is_some()
}

/// Parte una ruta virtual en el archivo comprimido y la ruta de dentro (con `/`, vacía = raíz).
/// `None` si la ruta no pasa por ningún archivo comprimido. Solo mira el disco en los componentes
/// cuyo nombre parece un comprimido.
pub fn split(path: &Path) -> Option<(PathBuf, String)> {
    let mut inner: Vec<String> = Vec::new();
    let mut cur = path;
    loop {
        if kind_of(cur).is_some() && cur.is_file() {
            inner.reverse();
            return Some((cur.to_path_buf(), inner.join("/")));
        }
        inner.push(cur.file_name()?.to_string_lossy().into_owned());
        cur = cur.parent()?;
    }
}

/// Una ruta dentro de un comprimido (no el comprimido en sí).
pub fn is_inside(path: &Path) -> bool {
    !path.exists() && split(path).is_some_and(|(_, inner)| !inner.is_empty())
}

/// Un archivo (no carpeta) de dentro de un comprimido.
pub fn is_inner_file(path: &Path) -> bool {
    is_inside(path) && split(path).is_some_and(|(a, inner)| open(&a).is_ok_and(|l| l.get(&inner).is_some_and(|n| !n.dir)))
}

// --- Índice de lo que hay dentro ---

#[derive(Clone, Debug)]
pub struct Node {
    /// Ruta dentro del comprimido, con `/`, sin barras al principio ni al final.
    pub path: Box<str>,
    pub size: u64,
    pub packed: u64,
    /// Milisegundos Unix (0 = desconocida).
    pub modified: i64,
    pub dir: bool,
}

impl Node {
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
    pub fn entry(&self) -> Entry {
        Entry {
            name: self.name().into(),
            size: if self.dir { 0 } else { self.size },
            modified: self.modified,
            attrs: if self.dir { ATTR_DIRECTORY } else { 0 },
        }
    }
}

pub struct Listing {
    pub kind: Kind,
    /// Ordenados por ruta, con las carpetas que solo aparecen implícitas añadidas.
    pub nodes: Vec<Node>,
}

impl Listing {
    fn new(kind: Kind, mut nodes: Vec<Node>) -> Listing {
        // Las carpetas implícitas ("a/b/c.txt" sin entrada para "a" ni "a/b").
        let mut seen: HashSet<Box<str>> = nodes.iter().filter(|n| n.dir).map(|n| n.path.clone()).collect();
        let mut extra = Vec::new();
        for n in &nodes {
            let mut p: &str = &n.path;
            while let Some(i) = p.rfind('/') {
                p = &p[..i];
                if !seen.insert(p.into()) {
                    break;
                }
                extra.push(Node { path: p.into(), size: 0, packed: 0, modified: n.modified, dir: true });
            }
        }
        nodes.extend(extra);
        nodes.sort_by(|a, b| a.path.cmp(&b.path).then(b.dir.cmp(&a.dir)));
        // Repetidos (el mismo archivo añadido dos veces a un tar): se queda el último, como al extraer.
        nodes.dedup_by(|later, earlier| {
            if later.path == earlier.path && later.dir == earlier.dir {
                std::mem::swap(later, earlier);
                true
            } else {
                false
            }
        });
        Listing { kind, nodes }
    }

    /// Lo que cuelga de `inner` (todo, a cualquier profundidad).
    pub fn subtree<'a>(&'a self, inner: &str) -> &'a [Node] {
        if inner.is_empty() {
            return &self.nodes;
        }
        let prefix = format!("{inner}/");
        let start = self.nodes.partition_point(|n| *n.path < *prefix);
        let len = self.nodes[start..].partition_point(|n| n.path.starts_with(&prefix));
        &self.nodes[start..start + len]
    }

    /// Lo que hay directamente en la carpeta `inner`.
    pub fn children<'a>(&'a self, inner: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        let skip = if inner.is_empty() { 0 } else { inner.len() + 1 };
        self.subtree(inner).iter().filter(move |n| !n.path[skip..].contains('/'))
    }

    pub fn get(&self, inner: &str) -> Option<&Node> {
        let i = self.nodes.binary_search_by(|n| (*n.path).cmp(inner)).ok()?;
        Some(&self.nodes[i])
    }

    pub fn is_dir(&self, inner: &str) -> bool {
        inner.is_empty() || self.get(inner).is_some_and(|n| n.dir)
    }

    /// (archivos, carpetas, tamaño, comprimido)
    pub fn totals(&self) -> (usize, usize, u64, u64) {
        let mut t = (0, 0, 0, 0);
        for n in &self.nodes {
            if n.dir {
                t.1 += 1;
            } else {
                t.0 += 1;
                t.2 += n.size;
                t.3 += n.packed;
            }
        }
        t
    }
}

type CacheKey = (PathBuf, u64, i64);
static CACHE: Mutex<Vec<(CacheKey, Arc<Listing>)>> = Mutex::new(Vec::new());

// --- Contraseñas ---

/// El error de un comprimido cifrado sin contraseña (la interfaz la pide al verlo).
pub const NEEDS_PASSWORD: &str = "Está protegido con contraseña";
/// El error con una contraseña equivocada.
pub const WRONG_PASSWORD: &str = "La contraseña no es correcta";

/// Contraseñas escritas en esta sesión, por comprimido (solo en memoria, nunca en disco).
static PASSWORDS: Mutex<Option<HashMap<PathBuf, String>>> = Mutex::new(None);

pub fn set_password(archive: &Path, password: &str) {
    PASSWORDS.lock().unwrap().get_or_insert_default().insert(archive.to_path_buf(), password.to_string());
}

pub(crate) fn password(archive: &Path) -> Option<String> {
    PASSWORDS.lock().unwrap().as_ref()?.get(archive).cloned()
}

/// ¿Se conoce ya la contraseña (está abierto)?
pub fn unlocked(archive: &Path) -> bool {
    password(archive).is_some()
}

/// Lo que se sacó a la carpeta temporal de cada comprimido (para borrarlo al cerrar una bóveda).
static MATERIALIZED: Mutex<Option<HashMap<PathBuf, HashSet<PathBuf>>>> = Mutex::new(None);

/// Cierra un comprimido cifrado: olvida la contraseña y su índice, y borra lo que se sacó de él a
/// la carpeta temporal (para verlo o abrirlo). Devuelve si estaba abierto.
pub fn lock(archive: &Path) -> bool {
    let was = PASSWORDS.lock().unwrap().as_mut().and_then(|m| m.remove(archive)).is_some();
    CACHE.lock().unwrap().retain(|(k, _)| k.0 != archive);
    let dirs = MATERIALIZED.lock().unwrap().as_mut().and_then(|m| m.remove(archive)).unwrap_or_default();
    for d in dirs {
        let _ = std::fs::remove_dir_all(d);
    }
    was
}

/// Las bóvedas abiertas ahora mismo.
pub fn unlocked_vaults() -> Vec<PathBuf> {
    PASSWORDS.lock().unwrap().as_ref().map(|m| m.keys().filter(|p| is_vault(p)).cloned().collect()).unwrap_or_default()
}

/// ¿Este error se arregla escribiendo la contraseña?
pub fn needs_password(err: &str) -> bool {
    err.contains(NEEDS_PASSWORD) || err.contains(WRONG_PASSWORD)
}

/// Traduce un error de las bibliotecas: si habla de contraseñas, a uno de los dos de arriba.
fn pw_err(archive: &Path, e: impl std::fmt::Display) -> String {
    let s = e.to_string();
    let l = s.to_lowercase();
    if l.contains("password") || l.contains("encrypt") || l.contains("crc") && password(archive).is_some() {
        if password(archive).is_some() { WRONG_PASSWORD.into() } else { NEEDS_PASSWORD.into() }
    } else {
        s
    }
}

fn cache_key(path: &Path) -> Result<CacheKey, String> {
    let m = std::fs::metadata(path).map_err(|e| e.to_string())?;
    let t = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64);
    Ok((path.to_path_buf(), m.len(), t))
}

/// Lo que hay dentro de `path` (de la caché si el archivo no ha cambiado).
pub fn open(path: &Path) -> Result<Arc<Listing>, String> {
    let kind = kind_of(path).ok_or("No es un archivo comprimido")?;
    let key = cache_key(path)?;
    if let Some((_, l)) = CACHE.lock().unwrap().iter().find(|(k, _)| *k == key) {
        return Ok(l.clone());
    }
    let nodes = read_nodes(kind, path)?;
    let l = Arc::new(Listing::new(kind, nodes));
    let mut c = CACHE.lock().unwrap();
    c.retain(|(k, _)| k.0 != key.0);
    c.insert(0, (key, l.clone()));
    c.truncate(6);
    Ok(l)
}

/// Lo que hay en una carpeta de dentro de un comprimido, como entradas de un listado.
pub fn list_dir(archive: &Path, inner: &str) -> Result<Vec<Entry>, String> {
    let l = open(archive)?;
    if !l.is_dir(inner) {
        return Err(format!("«{inner}» no está dentro de «{}»", archive.file_name().unwrap_or_default().to_string_lossy()));
    }
    Ok(l.children(inner).map(Node::entry).collect())
}

/// Nombre de dentro limpio: barras `/`, sin `.` ni vacíos; caracteres que Windows no admite
/// cambiados por `_`. `None` si intenta salirse (`..`): esa entrada no se muestra ni se extrae.
fn clean(name: &str) -> Option<String> {
    let mut parts = Vec::new();
    for part in name.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => return None,
            p => {
                let p: String = p.chars().map(|c| if "<>:\"|?*".contains(c) || (c as u32) < 32 { '_' } else { c }).collect();
                let p = p.trim_end_matches([' ', '.']);
                parts.push(if p.is_empty() { "_".to_string() } else { p.to_string() });
            }
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

fn local_ms(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> i64 {
    use chrono::TimeZone;
    chrono::NaiveDate::from_ymd_opt(y, mo, d)
        .and_then(|d| d.and_hms_opt(h, mi, s))
        .and_then(|t| chrono::Local.from_local_datetime(&t).earliest())
        .map_or(0, |t| t.timestamp_millis())
}

fn dos_time(t: u32) -> i64 {
    let (date, time) = (t >> 16, t & 0xFFFF);
    local_ms(1980 + (date >> 9) as i32, (date >> 5) & 15, date & 31, time >> 11, (time >> 5) & 63, (time & 31) * 2)
}

fn read_nodes(kind: Kind, path: &Path) -> Result<Vec<Node>, String> {
    let open = || File::open(path).map_err(|e| e.to_string());
    let mut out = Vec::new();
    match kind {
        Kind::Zip => {
            let mut z = ZipArchive::new(BufReader::new(open()?)).map_err(|e| e.to_string())?;
            for i in 0..z.len() {
                let f = z.by_index_raw(i).map_err(|e| e.to_string())?;
                let Some(p) = f.name().ok().and_then(|n| clean(&n)) else { continue };
                let modified = f
                    .last_modified()
                    .map_or(0, |t| local_ms(t.year() as i32, t.month() as u32, t.day() as u32, t.hour() as u32, t.minute() as u32, t.second() as u32));
                out.push(Node { path: p.into(), size: f.size(), packed: f.compressed_size(), modified, dir: f.is_dir() });
            }
        }
        Kind::SevenZ => {
            let pw = password(path).map_or_else(sevenz_rust2::Password::empty, |p| sevenz_rust2::Password::new(&p));
            let a = sevenz_rust2::Archive::open_with_password(path, &pw).map_err(|e| pw_err(path, e))?;
            for f in &a.files {
                if f.is_anti_item {
                    continue;
                }
                let Some(p) = clean(f.name()) else { continue };
                let ft: u64 = f.last_modified_date().into();
                let modified = if f.has_last_modified_date { crate::core::entry::filetime_to_unix_ms(ft) } else { 0 };
                out.push(Node { path: p.into(), size: f.size(), packed: f.compressed_size, modified, dir: f.is_directory() });
            }
        }
        Kind::Rar => {
            let a = rar_open(path)?;
            for e in a.entries() {
                // Las continuaciones de un miembro partido entre volúmenes no son otro archivo.
                if e.split_before || e.is_link {
                    continue;
                }
                let Some(p) = clean(&e.name) else { continue };
                let modified = e
                    .mtime
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as i64)
                    .or(e.dos_time.map(dos_time))
                    .unwrap_or(0);
                out.push(Node { path: p.into(), size: e.size, packed: e.packed_size, modified, dir: e.is_dir });
            }
        }
        Kind::Tar | Kind::TarGz | Kind::TarXz | Kind::TarBz2 => {
            let mut t = tar::Archive::new(tar_reader(kind, open()?));
            for e in t.entries().map_err(|e| e.to_string())? {
                let e = e.map_err(|e| e.to_string())?;
                let h = e.header();
                let dir = h.entry_type().is_dir();
                if !(dir || h.entry_type().is_file()) {
                    continue;
                }
                let Some(p) = e.path().ok().and_then(|p| clean(&p.to_string_lossy())) else { continue };
                let size = h.size().unwrap_or(0);
                let modified = h.mtime().map_or(0, |s| s as i64 * 1000);
                out.push(Node { path: p.into(), size, packed: size, modified, dir });
            }
        }
        Kind::Iso => {
            let mut f = BufReader::new(open()?);
            for n in iso::list(&mut f)? {
                let Some(p) = clean(&n.path) else { continue };
                out.push(Node { path: p.into(), size: n.size, packed: n.size, modified: n.modified, dir: n.dir });
            }
        }
    }
    Ok(out)
}


/// Los RAR se leen con rarchive (Rust, licencia MIT; sin UnRAR).
fn rar_open(path: &Path) -> Result<rarchive::Archive, String> {
    rarchive::Archive::open_with_password(path, password(path).as_deref()).map_err(|e| rar_err(path, e))
}

fn rar_err(archive: &Path, e: rarchive::Error) -> String {
    match e {
        rarchive::Error::NeedPassword if password(archive).is_none() => NEEDS_PASSWORD.into(),
        rarchive::Error::NeedPassword | rarchive::Error::BadPassword => WRONG_PASSWORD.into(),
        e => pw_err(archive, e),
    }
}

/// Lo que va saliendo de un miembro: en memoria si es pequeño, si no a un temporal.
enum RarBuf {
    Mem(Vec<u8>),
    File(std::io::BufWriter<File>),
}

/// rarchive entrega los bytes a trozos; `got` quiere leerlos: se juntan y se le pasan al final.
struct RarSink<'a> {
    want: &'a mut dyn FnMut(&str) -> bool,
    got: &'a mut dyn FnMut(&str, &mut dyn Read) -> Result<(), String>,
    cancel: &'a AtomicBool,
    cur: Option<(String, RarBuf)>,
    tmp: PathBuf,
    err: Option<String>,
}

impl RarSink<'_> {
    fn fail(&mut self, e: String) -> std::io::Error {
        let io = std::io::Error::other(e.clone());
        self.err.get_or_insert(e);
        io
    }
    fn check(&mut self) -> std::io::Result<()> {
        if self.cancel.load(Ordering::Relaxed) { Err(self.fail("Cancelado".into())) } else { Ok(()) }
    }
}

impl rarchive::Sink for RarSink<'_> {
    fn begin(&mut self, e: &rarchive::Entry) -> std::io::Result<bool> {
        self.check()?;
        if e.is_dir || e.is_link {
            return Ok(false);
        }
        let Some(p) = clean(&e.name) else { return Ok(false) };
        if !(self.want)(&p) {
            return Ok(false);
        }
        // (en las pruebas, más bajo: para pasar también por el temporal)
        const IN_MEMORY: u64 = if cfg!(test) { 1 << 20 } else { 64 << 20 };
        let buf = if e.size <= IN_MEMORY {
            RarBuf::Mem(Vec::with_capacity(e.size as usize))
        } else {
            std::fs::create_dir_all(temp_root())?;
            RarBuf::File(std::io::BufWriter::with_capacity(1 << 20, File::create(&self.tmp)?))
        };
        self.cur = Some((p, buf));
        Ok(true)
    }

    fn data(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.check()?;
        match &mut self.cur {
            Some((_, RarBuf::Mem(v))) => v.extend_from_slice(bytes),
            Some((_, RarBuf::File(f))) => f.write_all(bytes)?,
            None => {}
        }
        Ok(())
    }

    fn end(&mut self, _: &rarchive::Entry) -> std::io::Result<()> {
        let Some((p, buf)) = self.cur.take() else { return Ok(()) };
        let r = match buf {
            RarBuf::Mem(v) => (self.got)(&p, &mut std::io::Cursor::new(v)),
            RarBuf::File(f) => {
                let r = f.into_inner().map_err(|e| e.to_string()).and_then(|f| {
                    drop(f);
                    File::open(&self.tmp).map_err(|e| e.to_string()).and_then(|mut f| (self.got)(&p, &mut f))
                });
                let _ = std::fs::remove_file(&self.tmp);
                r
            }
        };
        r.map_err(|e| self.fail(e))
    }
}

fn tar_reader(kind: Kind, f: File) -> Box<dyn Read> {
    let f = BufReader::with_capacity(256 * 1024, f);
    match kind {
        Kind::TarGz => Box::new(flate2::read::MultiGzDecoder::new(f)),
        Kind::TarXz => Box::new(lzma_rust2::XzReader::new(f, true)),
        Kind::TarBz2 => Box::new(bzip2::read::MultiBzDecoder::new(f)),
        _ => Box::new(f),
    }
}

/// Recorre los archivos de dentro en el orden del comprimido. `want` decide (por la ruta limpia)
/// cuáles leer; `got` recibe su contenido. Las carpetas no pasan por aquí.
fn each_file(
    kind: Kind,
    path: &Path,
    cancel: &AtomicBool,
    want: &mut dyn FnMut(&str) -> bool,
    got: &mut dyn FnMut(&str, &mut dyn Read) -> Result<(), String>,
) -> Result<(), String> {
    let open = || File::open(path).map_err(|e| e.to_string());
    let cancelled = || cancel.load(Ordering::Relaxed);
    match kind {
        Kind::Zip => {
            let mut z = ZipArchive::new(BufReader::new(open()?)).map_err(|e| e.to_string())?;
            let pw = password(path);
            for i in 0..z.len() {
                if cancelled() {
                    return Err("Cancelado".into());
                }
                let Some(p) = z.name_for_index(i).and_then(|n| n.ok()).and_then(|n| clean(&n)) else { continue };
                if !want(&p) {
                    continue;
                }
                let mut f = match &pw {
                    Some(p) => z.by_index_decrypt(i, p.as_bytes()),
                    None => z.by_index(i),
                }
                .map_err(|e| pw_err(path, e))?;
                if f.is_dir() {
                    continue;
                }
                got(&p, &mut f)?;
            }
        }
        Kind::SevenZ => {
            let pw = password(path).map_or_else(sevenz_rust2::Password::empty, |p| sevenz_rust2::Password::new(&p));
            let mut r = sevenz_rust2::ArchiveReader::open(path, pw).map_err(|e| pw_err(path, e))?;
            let mut err = None;
            r.for_each_entries(|e, data| {
                if cancelled() {
                    err = Some("Cancelado".to_string());
                    return Ok(false);
                }
                if e.is_directory() || e.is_anti_item {
                    return Ok(true);
                }
                if let Some(p) = clean(e.name())
                    && want(&p)
                    && let Err(x) = got(&p, data)
                {
                    err = Some(x);
                    return Ok(false);
                }
                Ok(true)
            })
            .map_err(|e| pw_err(path, e))?;
            if let Some(e) = err {
                return Err(e);
            }
        }
        Kind::Rar => {
            let a = rar_open(path)?;
            a.verify_password().map_err(|e| rar_err(path, e))?;
            let mut sink = RarSink { want, got, cancel, cur: None, tmp: temp_root().join(format!("rar-{}", std::process::id())), err: None };
            let r = a.extract(&mut sink);
            if let Some((_, RarBuf::File(_))) = sink.cur.take() {
                let _ = std::fs::remove_file(&sink.tmp);
            }
            if let Some(e) = sink.err {
                return Err(e);
            }
            r.map_err(|e| rar_err(path, e))?;
        }
        Kind::Tar | Kind::TarGz | Kind::TarXz | Kind::TarBz2 => {
            let mut t = tar::Archive::new(tar_reader(kind, open()?));
            for e in t.entries().map_err(|e| e.to_string())? {
                if cancelled() {
                    return Err("Cancelado".into());
                }
                let mut e = e.map_err(|e| e.to_string())?;
                if !e.header().entry_type().is_file() {
                    continue;
                }
                let Some(p) = e.path().ok().and_then(|p| clean(&p.to_string_lossy())) else { continue };
                if want(&p) {
                    got(&p, &mut e)?;
                }
            }
        }
        Kind::Iso => {
            let mut f = BufReader::new(open()?);
            for n in iso::list(&mut f)? {
                if cancelled() {
                    return Err("Cancelado".into());
                }
                if n.dir {
                    continue;
                }
                let Some(p) = clean(&n.path) else { continue };
                if want(&p) {
                    let mut r = iso::reader(&mut f, &n).map_err(|e| e.to_string())?;
                    got(&p, &mut r)?;
                }
            }
        }
    }
    Ok(())
}

// --- Extraer ---

/// Un nombre libre junto a `p`: «nombre», «nombre (2)», «nombre (3)»…
pub fn free_name(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2..)
        .map(|n| p.with_file_name(format!("{stem} ({n}){ext}")))
        .find(|c| !c.exists())
        .unwrap()
}

/// El nombre de la carpeta para extraer `archive` («fotos.tar.gz» → «fotos»).
fn stem(archive: &Path) -> String {
    let name = archive.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let lower = name.to_ascii_lowercase();
    for ext in [".tar.gz", ".tar.xz", ".tar.bz2"] {
        if lower.ends_with(ext) {
            return name[..name.len() - ext.len()].to_string();
        }
    }
    archive.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Extraído".into())
}

/// Extrae `archive` en una carpeta nueva con su nombre, junto a él. Devuelve la carpeta.
pub fn extract(archive: &Path, cancel: &AtomicBool) -> Result<PathBuf, String> {
    let dest = free_name(&archive.with_file_name(stem(archive)));
    extract_to(archive, &dest, cancel)?;
    Ok(dest)
}

/// Extrae todo `archive` dentro de `dest`.
pub fn extract_to(archive: &Path, dest: &Path, cancel: &AtomicBool) -> Result<(), String> {
    let l = open(archive)?;
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    // Las carpetas vacías también.
    for n in l.nodes.iter().filter(|n| n.dir) {
        std::fs::create_dir_all(dest.join(&*n.path)).map_err(|e| e.to_string())?;
    }
    each_file(l.kind, archive, cancel, &mut |_| true, &mut |p, r| write_out(&dest.join(p), r))
}

fn write_out(out: &Path, r: &mut dyn Read) -> Result<(), String> {
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut w = BufWriter::new(File::create(out).map_err(|e| format!("{}: {e}", out.display()))?);
    std::io::copy(r, &mut w).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(())
}

/// Extrae unos elementos de dentro (rutas virtuales, archivos o carpetas del mismo comprimido)
/// dentro de `dest`, con su nombre (o «nombre (2)» si ya existe). Devuelve lo creado.
pub fn extract_items(items: &[PathBuf], dest: &Path, cancel: &AtomicBool) -> Result<Vec<PathBuf>, String> {
    let Some((archive, _)) = items.first().and_then(|p| split(p)) else {
        return Err("No está dentro de un archivo comprimido".into());
    };
    let l = open(&archive)?;
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    // Ruta de dentro de cada elemento → dónde va.
    let mut roots: Vec<(String, PathBuf)> = Vec::new();
    for it in items {
        let Some((a, inner)) = split(it) else { continue };
        if a != archive || inner.is_empty() {
            continue;
        }
        let name = inner.rsplit('/').next().unwrap_or(&inner);
        let mut out = free_name(&dest.join(name));
        while roots.iter().any(|(_, o)| *o == out) {
            out = free_name(&dest.join(format!("{} ({})", name, roots.len() + 2)));
        }
        roots.push((inner, out));
    }
    let target = |p: &str| -> Option<PathBuf> {
        roots.iter().find_map(|(inner, out)| {
            if p == inner {
                Some(out.clone())
            } else {
                p.strip_prefix(inner.as_str()).and_then(|r| r.strip_prefix('/')).map(|r| out.join(r))
            }
        })
    };
    for (inner, out) in &roots {
        if l.is_dir(inner) {
            std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
            for n in l.subtree(inner).iter().filter(|n| n.dir) {
                if let Some(t) = target(&n.path) {
                    std::fs::create_dir_all(t).map_err(|e| e.to_string())?;
                }
            }
        }
    }
    each_file(l.kind, &archive, cancel, &mut |p| target(p).is_some(), &mut |p, r| write_out(&target(p).unwrap(), r))?;
    Ok(roots.into_iter().map(|(_, o)| o).collect())
}

/// Lee entero cada archivo de dentro (así se comprueban las sumas CRC de ZIP, 7z y RAR). Devuelve
/// cuántos archivos y bytes se leyeron, o el primer error.
pub fn verify(archive: &Path, cancel: &AtomicBool) -> Result<(usize, u64), String> {
    let l = open(archive)?;
    let (mut files, mut bytes) = (0usize, 0u64);
    each_file(l.kind, archive, cancel, &mut |_| true, &mut |p, r| {
        let n = std::io::copy(r, &mut std::io::sink()).map_err(|e| format!("«{p}»: {e}"))?;
        files += 1;
        bytes += n;
        Ok(())
    })?;
    let expected = l.nodes.iter().filter(|n| !n.dir).count();
    if files < expected {
        return Err(format!("Solo se pudieron leer {files} de {expected} archivos"));
    }
    Ok((files, bytes))
}

/// Extrae todo junto al comprimido, sin carpeta nueva (lo que choque con algo que ya existe se
/// llama «nombre (2)»). Devuelve lo creado arriba del todo.
pub fn extract_here(archive: &Path, cancel: &AtomicBool) -> Result<Vec<PathBuf>, String> {
    let dir = archive.parent().ok_or("Sin carpeta")?;
    let tmp = dir.join(format!(".lince-extrayendo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let r = extract_to(archive, &tmp, cancel).and_then(|_| {
        let mut out = Vec::new();
        for e in std::fs::read_dir(&tmp).map_err(|e| e.to_string())?.flatten() {
            let to = free_name(&dir.join(e.file_name()));
            std::fs::rename(e.path(), &to).map_err(|e| e.to_string())?;
            out.push(to);
        }
        Ok(out)
    });
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

/// Carpeta de temporales del explorador para lo que se abre desde dentro de un comprimido.
pub fn temp_root() -> PathBuf {
    std::env::temp_dir().join("Lince").join("comprimidos")
}

/// Borra los temporales de sesiones anteriores (más de un día).
pub fn clean_temp() {
    let Ok(rd) = std::fs::read_dir(temp_root()) else { return };
    let day = std::time::Duration::from_secs(86_400);
    for e in rd.flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age > day);
        if old {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Si sacar un archivo suelto es barato (sin descomprimir todo lo anterior): ZIP, ISO, tar sin
/// comprimir y RAR. Para miniaturas, que se piden de muchos a la vez.
pub fn random_access(path: &Path) -> bool {
    split(path).and_then(|(a, _)| kind_of(&a)).is_some_and(|k| matches!(k, Kind::Zip | Kind::Iso | Kind::Tar | Kind::Rar))
}

/// Un archivo de dentro de un comprimido, en disco: lo extrae a la carpeta temporal (una vez por
/// versión del comprimido) y devuelve dónde quedó. Para abrirlo, verlo o copiarlo.
pub fn materialize(path: &Path, max_size: u64) -> Result<PathBuf, String> {
    let (archive, inner) = split(path).ok_or("No está dentro de un archivo comprimido")?;
    let l = open(&archive)?;
    let node = l.get(&inner).ok_or("No se encuentra dentro del archivo")?;
    if node.size > max_size {
        return Err("Demasiado grande".into());
    }
    let key = cache_key(&archive)?;
    let mut h = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(&key, &mut h);
    let dir = temp_root().join(format!("{:016x}", std::hash::Hasher::finish(&h)));
    MATERIALIZED.lock().unwrap().get_or_insert_default().entry(archive.clone()).or_default().insert(dir.clone());
    // Con las barras de Windows: con «/» el shell no da miniaturas ni vista previa.
    let out = dir.join(inner.replace('/', "\\"));
    if out.metadata().is_ok_and(|m| m.len() == node.size) {
        return Ok(out);
    }
    if node.dir {
        let r = extract_items(&[path.to_path_buf()], out.parent().unwrap(), &AtomicBool::new(false))?;
        return r.into_iter().next().ok_or_else(|| "No se pudo extraer".into());
    }
    let tmp = out.with_extension("parcial");
    let done = std::cell::Cell::new(false);
    each_file(l.kind, &archive, &AtomicBool::new(false), &mut |p| !done.get() && p == inner, &mut |_, r| {
        write_out(&tmp, r)?;
        done.set(true);
        Ok(())
    })?;
    if !done.get() {
        return Err("No se encuentra dentro del archivo".into());
    }
    let _ = std::fs::remove_file(&out);
    std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
    Ok(out)
}

// --- Vista previa ---

/// El contenido de un comprimido (o de una carpeta de dentro) como texto para la vista previa.
pub fn listing_text(path: &Path) -> Option<String> {
    let (archive, inner) = split(path)?;
    // Un .tar.gz enorme hay que descomprimirlo entero para listarlo: no al pasar por encima.
    if matches!(l_kind(&archive), Some(Kind::TarGz | Kind::TarXz | Kind::TarBz2)) && std::fs::metadata(&archive).ok()?.len() > 512 << 20 {
        return None;
    }
    let l = open(&archive).ok()?;
    if !l.is_dir(&inner) {
        return None;
    }
    let mut out = String::new();
    if inner.is_empty() {
        let (files, dirs, size, packed) = l.totals();
        out.push_str(&format!("{files} archivo(s), {dirs} carpeta(s)\n{} sin comprimir", crate::core::format::size_human(size)));
        if packed > 0 && packed != size {
            out.push_str(&format!(", {} comprimido", crate::core::format::size_human(packed)));
        }
        out.push_str("\n\n");
    }
    let mut kids: Vec<&Node> = l.children(&inner).collect();
    kids.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| crate::core::natsort::natural_cmp(a.name(), b.name())));
    // El tamaño delante, alineado: los nombres largos se cortan por la derecha sin taparlo.
    for n in kids.iter().take(300) {
        if n.dir {
            out.push_str(&format!("{:>10}  {}/\n", "", n.name()));
        } else {
            out.push_str(&format!("{:>10}  {}\n", crate::core::format::size_human(n.size), n.name()));
        }
    }
    if kids.len() > 300 {
        out.push_str(&format!("… y {} más\n", kids.len() - 300));
    }
    Some(out)
}

fn l_kind(p: &Path) -> Option<Kind> {
    kind_of(p)
}

// --- Buscar dentro ---

/// Lo que hay bajo `inner` (con `recursive`, a cualquier profundidad) con su carpeta virtual.
pub fn walk(archive: &Path, inner: &str, recursive: bool) -> Result<Vec<(PathBuf, Entry)>, String> {
    let l = open(archive)?;
    let skip = if inner.is_empty() { 0 } else { inner.len() + 1 };
    let mut parents: HashMap<&str, PathBuf> = HashMap::new();
    let mut out = Vec::new();
    for n in l.subtree(inner) {
        let rel = &n.path[skip..];
        if !recursive && rel.contains('/') {
            continue;
        }
        let parent_inner = n.path.rfind('/').map_or("", |i| &n.path[..i]);
        let parent = parents
            .entry(parent_inner)
            .or_insert_with(|| parent_inner.split('/').filter(|s| !s.is_empty()).fold(archive.to_path_buf(), |p, s| p.join(s)))
            .clone();
        out.push((parent, n.entry()));
    }
    Ok(out)
}

// --- Comprimir ---

/// El ZIP que tendría `paths`: «nombre.zip» si es uno, «Archivo.zip» si son varios.
pub fn zip_name_for(paths: &[PathBuf]) -> Option<PathBuf> {
    let first = paths.first()?;
    let dir = first.parent()?;
    let name = if paths.len() == 1 {
        format!("{}.zip", first.file_stem().unwrap_or(first.as_os_str()).to_string_lossy())
    } else {
        "Archivo.zip".to_string()
    };
    Some(free_name(&dir.join(name)))
}

/// Cómo comprimir: ZIP (lo abre cualquiera) o 7z (más pequeño), con contraseña o sin ella.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pack {
    pub seven: bool,
    /// Cifrado AES-256 (en 7z, también los nombres).
    pub password: Option<String>,
}

/// Comprime `paths` (archivos y carpetas enteras) en `dest` como ZIP.
pub fn compress(paths: &[PathBuf], dest: &Path, cancel: &AtomicBool) -> Result<(), String> {
    compress_with(paths, dest, &Pack::default(), cancel)
}

/// Comprime `paths` en `dest` como diga `pack`. Si falla o se cancela, no deja el archivo a medias.
pub fn compress_with(paths: &[PathBuf], dest: &Path, pack: &Pack, cancel: &AtomicBool) -> Result<(), String> {
    let password = pack.password.as_deref().filter(|p| !p.is_empty());
    let r = if pack.seven { compress_7z(paths, dest, password, cancel) } else { compress_zip(paths, dest, password, cancel) };
    if r.is_err() {
        let _ = std::fs::remove_file(dest);
    }
    r
}

/// Cómo se cifra un 7z con contraseña. Una bóveda se reescribe entera cada vez que se le mete o
/// quita algo, así que comprime poco (rápido; fotos y vídeos no se comprimen de todos modos).
pub(crate) fn seven_methods(password: &str, vault: bool) -> Vec<sevenz_rust2::EncoderConfiguration> {
    use sevenz_rust2::encoder_options::{AesEncoderOptions, Lzma2Options};
    use sevenz_rust2::{EncoderMethod, Password};
    let aes = AesEncoderOptions::new(Password::new(password)).into();
    if vault { vec![aes, Lzma2Options::from_level(1).into()] } else { vec![aes, EncoderMethod::LZMA2.into()] }
}

/// Crea una bóveda en `dest` con la contraseña, vacía o con copias de `paths` dentro.
pub fn create_vault(dest: &Path, password: &str, paths: &[PathBuf], cancel: &AtomicBool) -> Result<(), String> {
    if password.is_empty() {
        return Err("La bóveda necesita una contraseña".into());
    }
    let r = compress_7z(paths, dest, Some(password), cancel);
    if r.is_err() {
        let _ = std::fs::remove_file(dest);
    } else {
        set_password(dest, password);
    }
    r
}

fn compress_7z(paths: &[PathBuf], dest: &Path, password: Option<&str>, cancel: &AtomicBool) -> Result<(), String> {
    use sevenz_rust2::{ArchiveEntry, ArchiveWriter};
    let mut w = ArchiveWriter::new(BufWriter::new(File::create(dest).map_err(|e| e.to_string())?)).map_err(|e| e.to_string())?;
    if let Some(p) = password {
        w.set_content_methods(seven_methods(p, is_vault(dest)));
        w.set_encrypt_header(true);
    }
    fn walk(w: &mut ArchiveWriter<BufWriter<File>>, p: &Path, base: &Path, cancel: &AtomicBool) -> Result<(), String> {
        if cancel.load(Ordering::Relaxed) {
            return Err("Cancelado".into());
        }
        let rel = p.strip_prefix(base).unwrap_or(p).to_string_lossy().replace('\\', "/");
        let meta = std::fs::symlink_metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
        if meta.is_dir() {
            w.push_archive_entry::<&[u8]>(ArchiveEntry::from_path(p, rel), None).map_err(|e| e.to_string())?;
            let mut kids: Vec<PathBuf> = std::fs::read_dir(p).map_err(|e| format!("{}: {e}", p.display()))?.filter_map(|e| e.ok().map(|e| e.path())).collect();
            kids.sort();
            for k in kids {
                walk(w, &k, base, cancel)?;
            }
        } else if meta.is_file() {
            let f = BufReader::new(File::open(p).map_err(|e| format!("{}: {e}", p.display()))?);
            w.push_archive_entry(ArchiveEntry::from_path(p, rel), Some(f)).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        Ok(())
    }
    for p in paths {
        walk(&mut w, p, p.parent().unwrap_or(Path::new("")), cancel)?;
    }
    w.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn compress_zip(paths: &[PathBuf], dest: &Path, password: Option<&str>, cancel: &AtomicBool) -> Result<(), String> {
    {
        let mut w = ZipWriter::new(BufWriter::new(File::create(dest).map_err(|e| e.to_string())?));
        let mut opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).large_file(false);
        if let Some(p) = password {
            opts = opts.with_aes_encryption(zip::AesMode::Aes256, p);
        }
        for p in paths {
            let base = p.parent().unwrap_or(Path::new(""));
            add(&mut w, p, base, opts, cancel)?;
        }
        w.finish().map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn add(w: &mut ZipWriter<BufWriter<File>>, p: &Path, base: &Path, opts: zip::write::FileOptions<'_, '_, ()>, cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelado".into());
    }
    let rel = p.strip_prefix(base).unwrap_or(p).to_string_lossy().replace('\\', "/");
    let meta = std::fs::symlink_metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
    if meta.is_dir() {
        w.add_directory(format!("{rel}/"), opts).map_err(|e| e.to_string())?;
        let mut kids: Vec<PathBuf> = std::fs::read_dir(p).map_err(|e| format!("{}: {e}", p.display()))?.filter_map(|e| e.ok().map(|e| e.path())).collect();
        kids.sort();
        for k in kids {
            add(w, &k, base, opts, cancel)?;
        }
    } else if meta.is_file() {
        let big = meta.len() >= 0xFFFF_FFFF;
        w.start_file(rel, opts.large_file(big)).map_err(|e| e.to_string())?;
        let mut f = BufReader::new(File::open(p).map_err(|e| format!("{}: {e}", p.display()))?);
        std::io::copy(&mut f, w).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    #[test]
    fn extract_here_and_verify() {
        let base = std::env::temp_dir().join(format!("lince-aqui-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("fuente");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("a.txt"), "hola").unwrap();
        std::fs::write(src.join("sub").join("b.txt"), "adiós").unwrap();
        let out = base.join("salida");
        std::fs::create_dir_all(&out).unwrap();
        let zip = out.join("x.zip");
        super::compress(&[src.join("a.txt"), src.join("sub")], &zip, &Default::default()).unwrap();
        let (n, bytes) = super::verify(&zip, &Default::default()).unwrap();
        assert_eq!((n, bytes), (2, 4 + "adiós".len() as u64));
        let items = super::extract_here(&zip, &Default::default()).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(std::fs::read_to_string(out.join("a.txt")).unwrap(), "hola");
        assert!(out.join("sub").join("b.txt").is_file());
        // Otra vez: no pisa, busca nombres libres.
        let again = super::extract_here(&zip, &Default::default()).unwrap();
        assert!(again.iter().all(|p| p.exists() && !items.contains(p)));
        assert!(!std::fs::read_dir(&out).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with(".lince-extrayendo")));
        // Un comprimido roto no pasa la comprobación.
        let mut b = std::fs::read(&zip).unwrap();
        let mid = b.len() / 3;
        for x in &mut b[mid..mid + 8] {
            *x ^= 0xFF;
        }
        let bad = out.join("roto.zip");
        std::fs::write(&bad, b).unwrap();
        assert!(super::verify(&bad, &Default::default()).is_err());
        let _ = std::fs::remove_dir_all(&base);
    }

    use super::*;

    fn sandbox(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("exr-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("carpeta/dentro")).unwrap();
        std::fs::write(d.join("carpeta/a.txt"), "hola").unwrap();
        std::fs::write(d.join("carpeta/dentro/ñandú.txt"), "x".repeat(10_000)).unwrap();
        std::fs::write(d.join("suelto.md"), "# t").unwrap();
        d
    }

    #[test]
    fn compress_list_extract() {
        let d = sandbox("zip");
        let no = AtomicBool::new(false);

        let paths = vec![d.join("carpeta"), d.join("suelto.md")];
        let zip = zip_name_for(&paths).unwrap();
        assert_eq!(zip.file_name().unwrap(), "Archivo.zip");
        compress(&paths, &zip, &no).unwrap();

        let l = open(&zip).unwrap();
        let (files, dirs, size, packed) = l.totals();
        assert_eq!((files, dirs), (3, 2));
        assert_eq!(size, 4 + 10_000 + 3);
        assert!(packed < size);
        assert!(listing_text(&zip.join("carpeta")).unwrap().contains("dentro/"));

        let out = extract(&zip, &no).unwrap();
        assert_eq!(out.file_name().unwrap(), "Archivo");
        assert_eq!(std::fs::read_to_string(out.join("carpeta/a.txt")).unwrap(), "hola");
        assert_eq!(std::fs::read_to_string(out.join("carpeta/dentro/ñandú.txt")).unwrap().len(), 10_000);
        // Extraer otra vez no pisa: «Archivo (2)».
        assert_eq!(extract(&zip, &no).unwrap().file_name().unwrap(), "Archivo (2)");
        // Un solo elemento: «suelto.zip».
        assert_eq!(zip_name_for(&[d.join("suelto.md")]).unwrap().file_name().unwrap(), "suelto.zip");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn seven_and_passwords() {
        let d = sandbox("cifrado");
        let no = AtomicBool::new(false);
        let paths = vec![d.join("carpeta"), d.join("suelto.md")];
        // 7z sin contraseña: se lista y se extrae igual que un ZIP.
        let plain = d.join("plano.7z");
        compress_with(&paths, &plain, &Pack { seven: true, password: None }, &no).unwrap();
        assert_eq!(open(&plain).unwrap().totals().0, 3);
        let out = d.join("de7z");
        extract_to(&plain, &out, &no).unwrap();
        assert_eq!(std::fs::read_to_string(out.join("carpeta/dentro/ñandú.txt")).unwrap().len(), 10_000);
        for seven in [true, false] {
            let a = d.join(if seven { "secreto.7z" } else { "secreto.zip" });
            compress_with(&paths, &a, &Pack { seven, password: Some("clave ñ".into()) }, &no).unwrap();
            // Sin contraseña: el 7z ni se lista (nombres cifrados); el ZIP se lista pero no se extrae.
            let dest = d.join(format!("fuera-{seven}"));
            let err = if seven { open(&a).err().unwrap() } else { extract_to(&a, &dest, &no).err().unwrap() };
            assert!(needs_password(&err) && err == NEEDS_PASSWORD, "{err}");
            set_password(&a, "otra");
            let err = if seven { open(&a).err().unwrap() } else { extract_to(&a, &dest, &no).err().unwrap() };
            assert_eq!(err, WRONG_PASSWORD);
            set_password(&a, "clave ñ");
            assert_eq!(open(&a).unwrap().totals().0, 3);
            let _ = std::fs::remove_dir_all(&dest);
            extract_to(&a, &dest, &no).unwrap();
            assert_eq!(std::fs::read_to_string(dest.join("carpeta/a.txt")).unwrap(), "hola");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// RAR 5 de tests/data/rar (de rarchive): cifrados, sólidos, y uno grande que pasa por el temporal.
    #[test]
    fn rar() {
        let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/rar");
        let no = AtomicBool::new(false);
        let out = std::env::temp_dir().join(format!("lince-rar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        // Nombres cifrados: ni se lista sin la contraseña.
        let a = d.join("enc-solid-headers.rar");
        assert_eq!(open(&a).err().unwrap(), NEEDS_PASSWORD);
        set_password(&a, "mala");
        assert_eq!(open(&a).err().unwrap(), WRONG_PASSWORD);
        set_password(&a, "şifre 123");
        assert_eq!(open(&a).unwrap().totals().0, 3);
        extract_to(&a, &out.join("a"), &no).unwrap();
        let txt = std::fs::read_to_string(out.join("a/a.txt")).unwrap();
        assert!(txt.starts_with("Merhaba dünya") && txt.len() == 15_600);
        assert_eq!(std::fs::read(out.join("a/klasör/b.bin")).unwrap().len(), 120_000);
        assert_eq!(std::fs::metadata(out.join("a/klasör/boş.txt")).unwrap().len(), 0);
        // Nombres a la vista: se lista, pero extraer pide la contraseña.
        let b = d.join("enc-files.rar");
        assert_eq!(open(&b).unwrap().totals().0, 3);
        assert!(needs_password(&extract_to(&b, &out.join("b"), &no).err().unwrap()));
        set_password(&b, "şifre 123");
        let t = materialize(&b.join("klasör").join("b.bin"), u64::MAX).unwrap();
        assert_eq!(std::fs::read(&t).unwrap(), std::fs::read(out.join("a/klasör/b.bin")).unwrap());
        // Sólido, con un miembro de 4 MB (más que el límite en memoria de las pruebas).
        let c = d.join("many-blocks.rar");
        extract_to(&c, &out.join("c"), &no).unwrap();
        let big = walk(&c, "", true).unwrap().into_iter().find(|(_, e)| e.size == 4_000_000).expect("el de 4 MB");
        let name = big.0.join(&*big.1.name);
        let inner = name.strip_prefix(&c).unwrap();
        assert_eq!(std::fs::metadata(out.join("c").join(inner)).unwrap().len(), 4_000_000);
        assert!(!temp_root().join(format!("rar-{}", std::process::id())).exists());
        let _ = std::fs::remove_dir_all(&out);
    }

    /// `EXPLO_RAR_CIFRADO=carpeta` con `secreto.rar` (nombres cifrados) y `solo-datos.rar`, clave «clave123».
    #[test]
    #[ignore]
    fn rar_cifrado() {
        let d = PathBuf::from(std::env::var("EXPLO_RAR_CIFRADO").unwrap());
        let no = AtomicBool::new(false);
        let a = d.join("secreto.rar");
        assert_eq!(open(&a).err().unwrap(), NEEDS_PASSWORD);
        set_password(&a, "mala");
        assert_eq!(open(&a).err().unwrap(), WRONG_PASSWORD);
        set_password(&a, "clave123");
        assert_eq!(open(&a).unwrap().totals().0, 1);
        let b = d.join("solo-datos.rar");
        let out = std::env::temp_dir().join(format!("rar-cifrado-{}", std::process::id()));
        let err = extract_to(&b, &out, &no).err().unwrap();
        assert!(needs_password(&err), "{err}");
        set_password(&b, "clave123");
        extract_to(&b, &out, &no).unwrap();
        assert!(std::fs::read_to_string(out.join("nota.txt")).unwrap().starts_with("secreto"));
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn browse_inside() {
        let d = sandbox("dentro");
        let no = AtomicBool::new(false);
        let zip = d.join("x.zip");
        compress(&[d.join("carpeta"), d.join("suelto.md")], &zip, &no).unwrap();

        // Rutas virtuales.
        assert_eq!(split(&zip), Some((zip.clone(), String::new())));
        assert_eq!(split(&zip.join("carpeta").join("dentro")), Some((zip.clone(), "carpeta/dentro".into())));
        assert_eq!(split(&d.join("carpeta")), None);
        assert!(is_inside(&zip.join("carpeta")) && !is_inside(&zip));

        let mut root: Vec<String> = list_dir(&zip, "").unwrap().into_iter().map(|e| e.name.into()).collect();
        root.sort();
        assert_eq!(root, ["carpeta", "suelto.md"]);
        let inner = list_dir(&zip, "carpeta").unwrap();
        assert_eq!(inner.len(), 2);
        assert!(inner.iter().any(|e| &*e.name == "dentro" && e.is_dir()));
        assert!(list_dir(&zip, "no-existe").is_err());

        // Buscar dentro: todo bajo «carpeta».
        let all = walk(&zip, "carpeta", true).unwrap();
        assert!(all.iter().any(|(p, e)| &*e.name == "ñandú.txt" && *p == zip.join("carpeta").join("dentro")));

        // Abrir un archivo de dentro: se extrae a un temporal.
        let t = materialize(&zip.join("carpeta").join("a.txt"), u64::MAX).unwrap();
        assert_eq!(std::fs::read_to_string(&t).unwrap(), "hola");

        // Extraer una carpeta y un archivo sueltos.
        let dest = d.join("fuera");
        let out = extract_items(&[zip.join("carpeta").join("dentro"), zip.join("suelto.md")], &dest, &no).unwrap();
        assert_eq!(out, [dest.join("dentro"), dest.join("suelto.md")]);
        assert_eq!(std::fs::read_to_string(dest.join("dentro/ñandú.txt")).unwrap().len(), 10_000);
        assert!(!dest.join("a.txt").exists());
        // Otra vez: no pisa.
        let again = extract_items(&[zip.join("suelto.md")], &dest, &no).unwrap();
        assert_eq!(again, [dest.join("suelto (2).md")]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn tar_formats_and_7z() {
        let d = sandbox("tar");
        let no = AtomicBool::new(false);
        // tar.gz hecho aquí mismo.
        let tgz = d.join("x.tar.gz");
        {
            let gz = flate2::write::GzEncoder::new(File::create(&tgz).unwrap(), flate2::Compression::fast());
            let mut b = tar::Builder::new(gz);
            b.append_dir_all("carpeta", d.join("carpeta")).unwrap();
            b.append_path_with_name(d.join("suelto.md"), "suelto.md").unwrap();
            b.into_inner().unwrap().finish().unwrap();
        }
        assert_eq!(kind_of(&tgz), Some(Kind::TarGz));
        let l = open(&tgz).unwrap();
        assert_eq!(l.totals().0, 3);
        assert!(l.is_dir("carpeta/dentro"));
        let out = extract(&tgz, &no).unwrap();
        assert_eq!(out.file_name().unwrap(), "x");
        assert_eq!(std::fs::read_to_string(out.join("carpeta/a.txt")).unwrap(), "hola");

        // 7z con la librería en modo escritura no está (sin «compress»): uno mínimo hecho a mano
        // no merece la pena; basta con que un archivo que no es 7z dé error y no se cuelgue.
        std::fs::write(d.join("malo.7z"), b"no soy un 7z").unwrap();
        assert!(open(&d.join("malo.7z")).is_err());
        std::fs::write(d.join("malo.iso"), vec![0u8; 40_000]).unwrap();
        assert!(open(&d.join("malo.iso")).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Con archivos hechos por otros programas: `EXPLO_COMPRIMIDOS=<carpeta> cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn comprimidos_reales() {
        let dir = PathBuf::from(std::env::var("EXPLO_COMPRIMIDOS").expect("EXPLO_COMPRIMIDOS"));
        let no = AtomicBool::new(false);
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if kind_of(&p).is_none() {
                continue;
            }
            let t = std::time::Instant::now();
            let l = open(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let (files, dirs, size, _) = l.totals();
            let names: Vec<&str> = l.children("").map(|n| n.name()).collect();
            println!("{:?}: {files} archivos, {dirs} carpetas, {size} bytes en {:?}; raíz: {names:?}", p.file_name().unwrap(), t.elapsed());
            let first = l.nodes.iter().find(|n| !n.dir).unwrap();
            let virt = first.path.split('/').fold(p.clone(), |a, s| a.join(s));
            let real = materialize(&virt, u64::MAX).unwrap();
            assert_eq!(std::fs::metadata(&real).unwrap().len(), first.size, "{}", first.path);
            let out = dir.join("extraido").join(stem(&p));
            let _ = std::fs::remove_dir_all(&out);
            extract_to(&p, &out, &no).unwrap();
            let n = walk_disk(&out);
            assert_eq!(n, files, "{}", p.display());
        }
        let _ = std::fs::remove_dir_all(dir.join("extraido"));
    }

    fn walk_disk(d: &Path) -> usize {
        std::fs::read_dir(d).unwrap().flatten().map(|e| if e.path().is_dir() { walk_disk(&e.path()) } else { 1 }).sum()
    }

    #[test]
    fn clean_names() {
        assert_eq!(clean("a/b/c.txt").as_deref(), Some("a/b/c.txt"));
        assert_eq!(clean("./a\\b/").as_deref(), Some("a/b"));
        assert_eq!(clean("../../x"), None);
        assert_eq!(clean("C:/x").as_deref(), Some("C_/x"));
        assert_eq!(clean("a/con?.txt").as_deref(), Some("a/con_.txt"));
        assert_eq!(stem(Path::new("fotos.tar.gz")), "fotos");
        assert_eq!(stem(Path::new("fotos.zip")), "fotos");
    }
}
