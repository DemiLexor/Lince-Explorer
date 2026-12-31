//! Búsqueda avanzada: el nombre lo resuelve el índice (o el recorrido del disco) y después se
//! comprueban, en todos los núcleos, los filtros que necesitan más que el nombre: ruta, tamaño,
//! fecha y contenido. Los resultados se entregan por lotes según se confirman.

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crossbeam_channel::{RecvTimeoutError, unbounded};
use rayon::prelude::*;

use crate::core::entry::{ATTR_DIRECTORY, ATTR_HIDDEN, Entry};
use crate::core::query::Query;
use crate::search::service::Service;
use crate::search::walk::{self, Found};
use crate::win::listing;

/// Candidatos del índice que se comprueban como mucho con filtros avanzados. Si hay más, se
/// recorre el disco (que da tamaño y fecha sin coste) para no dar resultados incompletos.
const MAX_CANDIDATES: usize = 100_000;
/// Archivos más grandes no se leen al buscar por contenido.
const MAX_CONTENT_BYTES: u64 = 64 << 20;

pub struct Outcome {
    pub found: usize,
    /// Se usó el índice.
    pub indexed: bool,
    /// Por qué puede faltar algo.
    pub note: Option<&'static str>,
}

/// Busca `q` bajo `root` (o en todas las unidades si `everywhere`), mandando lotes a `emit`.
#[allow(clippy::too_many_arguments)]
pub fn run(
    q: &Query,
    index: Option<&Service>,
    root: &Path,
    everywhere: bool,
    hidden: bool,
    max: usize,
    cancel: &AtomicBool,
    mut emit: impl FnMut(Vec<Found>),
) -> Outcome {
    let advanced = q.is_advanced();
    let cap = match () {
        _ if !advanced => max,
        // Solo fecha o tamaño en todo el equipo: serían millones; se mira una parte y se avisa.
        _ if everywhere && q.name.is_all() => MAX_CANDIDATES / 4,
        _ => MAX_CANDIDATES,
    };
    // Cambios recientes en todo el equipo: el diario USN de cada unidad sabe qué cambió (como
    // «dm:today» en Everything), sin mirar millones de candidatos.
    if everywhere
        && let (Some(svc), Some((from, _))) = (index, q.date)
        && from > i64::MIN
    {
        let mut paths = Vec::new();
        let mut complete = true;
        let mut any = false;
        let mut visible: HashMap<PathBuf, bool> = HashMap::new();
        for slot in &svc.slots {
            match crate::win::usn::recent(&slot.root, from, 2_000_000) {
                Some((list, covered)) => {
                    any = true;
                    complete &= covered;
                    for r in list {
                        let is_dir = r.attrs & ATTR_DIRECTORY != 0;
                        let name = r.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        if !q.name.matches_kind(&name, is_dir) || !q.matches_path(&r.path) {
                            continue;
                        }
                        if !hidden && (r.attrs & ATTR_HIDDEN != 0 || name.starts_with('.') || !shown(r.path.parent(), &slot.root, &mut visible)) {
                            continue;
                        }
                        paths.push(r.path);
                    }
                }
                None => complete = false,
            }
        }
        if any {
            paths.sort_unstable();
            paths.dedup();
            let found = check(q, &paths, max, cancel, &mut emit);
            let note = (!complete).then_some("El diario de Windows no llega tan atrás en alguna unidad: puede faltar algo");
            return Outcome { found, indexed: true, note };
        }
    }

    let hits = index.and_then(|s| if everywhere { s.search_all(&q.name, hidden, cap + 1) } else { s.search(&q.name, root, hidden, cap + 1) });
    match hits {
        // Demasiados candidatos para comprobarlos uno a uno: mejor recorrer la carpeta.
        Some(h) if h.len() > cap && advanced && !everywhere => {}
        Some(mut h) => {
            let capped = h.len() > cap;
            h.truncate(cap);
            let paths: Vec<_> = h.into_iter().map(|h| h.path).filter(|p| q.matches_path(p)).collect();
            let found = check(q, &paths, max, cancel, &mut emit);
            let note = capped.then_some("Demasiados candidatos: afina el nombre o el tipo");
            return Outcome { found, indexed: true, note };
        }
        None => {}
    }

    // Sin índice (o con demasiados candidatos): recorrido en paralelo, filtrando lo que llega.
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = unbounded();
    let (r2, s2, m2) = (root.to_path_buf(), stop.clone(), q.name.clone());
    let wmax = if advanced { usize::MAX } else { max };
    let walker = std::thread::spawn(move || walk::search(&r2, &m2, hidden, wmax, &s2, tx));
    let mut found = 0;
    loop {
        if cancel.load(Ordering::Relaxed) || found >= max {
            stop.store(true, Ordering::Relaxed);
        }
        let batch: Vec<Found> = match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(b) => b,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        if stop.load(Ordering::Relaxed) {
            continue; // se vacía el canal hasta que el recorrido termine
        }
        let batch: Vec<Found> = if advanced {
            batch
                .into_par_iter()
                .filter(|f| {
                    let p = f.parent.join(&*f.entry.name);
                    q.matches_path(&p) && q.matches_meta(&f.entry) && content_ok(q, &p, &f.entry, cancel)
                })
                .collect()
        } else {
            batch
        };
        let batch = take(batch, max - found);
        found += batch.len();
        if !batch.is_empty() {
            emit(batch);
        }
    }
    let _ = walker.join();
    Outcome { found, indexed: false, note: None }
}

/// Comprueba los filtros en los candidatos, por trozos: los primeros resultados se ven enseguida
/// y se puede cancelar.
fn check(q: &Query, paths: &[PathBuf], max: usize, cancel: &AtomicBool, emit: &mut impl FnMut(Vec<Found>)) -> usize {
    let mut found = 0;
    for chunk in paths.chunks(if q.content.is_some() { 256 } else { 4096 }) {
        if cancel.load(Ordering::Relaxed) || found >= max {
            break;
        }
        let metas = metadata(chunk);
        let batch: Vec<Found> = chunk
            .par_iter()
            .zip(metas)
            .filter_map(|(p, entry)| {
                let entry = entry?;
                if !q.matches_meta(&entry) || !content_ok(q, p, &entry, cancel) {
                    return None;
                }
                Some(Found { parent: Arc::from(p.parent().unwrap_or(p)), entry })
            })
            .collect();
        let batch = take(batch, max - found);
        found += batch.len();
        if !batch.is_empty() {
            emit(batch);
        }
    }
    found
}

/// ¿Ninguna carpeta de `dir` hacia arriba (hasta la raíz) está oculta? Con caché: las rutas
/// comparten casi todos sus antecesores.
fn shown(dir: Option<&Path>, root: &Path, cache: &mut HashMap<PathBuf, bool>) -> bool {
    let Some(dir) = dir else { return true };
    if dir == root || dir.parent().is_none() {
        return true;
    }
    if let Some(&v) = cache.get(dir) {
        return v;
    }
    let own = dir.file_name().is_some_and(|n| !n.to_string_lossy().starts_with('.'))
        && listing::stat(dir).is_some_and(|e| !e.is_hidden());
    let v = own && shown(dir.parent(), root, cache);
    cache.insert(dir.to_path_buf(), v);
    v
}

/// Tamaño, fecha y atributos de cada ruta, en el mismo orden. Las carpetas con muchos candidatos
/// se listan una vez (una llamada da todo su contenido) en vez de preguntar archivo por archivo.
fn metadata(paths: &[PathBuf]) -> Vec<Option<Entry>> {
    let mut groups: HashMap<&Path, Vec<usize>> = HashMap::new();
    for (i, p) in paths.iter().enumerate() {
        groups.entry(p.parent().unwrap_or(p)).or_default().push(i);
    }
    let found: Vec<Vec<(usize, Entry)>> = groups
        .into_par_iter()
        .map(|(dir, idx)| {
            if idx.len() < 6 {
                return idx.into_iter().filter_map(|i| Some((i, listing::stat(&paths[i])?))).collect();
            }
            let want: HashMap<&std::ffi::OsStr, usize> = idx.iter().filter_map(|&i| Some((paths[i].file_name()?, i))).collect();
            let mut v = Vec::with_capacity(idx.len());
            let _ = listing::for_each_raw(dir, |d| {
                let e = listing::entry_from(d);
                if let Some(&i) = want.get(std::ffi::OsStr::new(&*e.name)) {
                    v.push((i, e));
                }
                v.len() < want.len()
            });
            v
        })
        .collect();
    let mut out: Vec<Option<Entry>> = vec![None; paths.len()];
    for (i, e) in found.into_iter().flatten() {
        out[i] = Some(e);
    }
    out
}

fn take(mut v: Vec<Found>, n: usize) -> Vec<Found> {
    v.truncate(n);
    v
}

fn content_ok(q: &Query, path: &Path, e: &Entry, cancel: &AtomicBool) -> bool {
    match &q.content {
        None => true,
        Some(needle) => !e.is_dir() && e.size <= MAX_CONTENT_BYTES && !cancel.load(Ordering::Relaxed) && file_contains(path, needle),
    }
}

/// ¿Aparece `needle` (sin distinguir mayúsculas en ASCII) dentro del archivo? Lee texto en UTF-8 o
/// UTF-16 y el texto de los documentos de Office/OpenDocument; los binarios se saltan.
pub fn file_contains(path: &Path, needle: &str) -> bool {
    let needle = needle.to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let ext = crate::core::entry::ext_of(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    if matches!(ext.as_str(), "docx" | "xlsx" | "pptx" | "odt" | "ods" | "odp") {
        return office_contains(path, needle.as_bytes());
    }
    if ext == "pdf" {
        return pdf_text(path).is_some_and(|t| t.to_lowercase().contains(&needle));
    }
    let Ok(mut f) = File::open(path) else { return false };
    let mut first = [0u8; 2];
    let n = f.read(&mut first).unwrap_or(0);
    if n == 2 && first == [0xFF, 0xFE] {
        // UTF-16 LE (archivos de texto de Windows, .reg, algunos .log).
        let mut rest = Vec::new();
        let _ = f.read_to_end(&mut rest);
        let units: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units).to_lowercase().contains(&needle);
    }
    let mut r = Prefixed { pre: first[..n].to_vec(), inner: f };
    stream_contains(&mut r, needle.as_bytes(), true)
}

struct Prefixed<R> {
    pre: Vec<u8>,
    inner: R,
}

impl<R: Read> Read for Prefixed<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if !self.pre.is_empty() {
            let n = self.pre.len().min(buf.len());
            buf[..n].copy_from_slice(&self.pre[..n]);
            self.pre.drain(..n);
            return Ok(n);
        }
        self.inner.read(buf)
    }
}

/// Busca por bloques, guardando el final de cada uno por si la palabra queda partida.
/// `skip_binary`: si el principio tiene bytes nulos, no es texto.
fn stream_contains(r: &mut impl Read, needle: &[u8], skip_binary: bool) -> bool {
    const BLOCK: usize = 256 << 10;
    let keep = needle.len() - 1;
    let mut buf = vec![0u8; BLOCK + keep];
    let mut have = 0usize;
    let mut first = true;
    loop {
        let n = match r.read(&mut buf[have..]) {
            Ok(0) | Err(_) => return false,
            Ok(n) => n,
        };
        let end = have + n;
        if first {
            first = false;
            if skip_binary && buf[..end.min(8192)].contains(&0) {
                return false;
            }
        }
        if find_ci(&buf[..end], needle) {
            return true;
        }
        let tail = end.min(keep);
        buf.copy_within(end - tail..end, 0);
        have = tail;
    }
}

fn find_ci(hay: &[u8], needle: &[u8]) -> bool {
    if needle.len() > hay.len() {
        return false;
    }
    let first = needle[0];
    hay.windows(needle.len()).any(|w| w[0].to_ascii_lowercase() == first && w.iter().zip(needle).all(|(a, b)| a.to_ascii_lowercase() == *b))
}

/// Word, Excel, PowerPoint y OpenDocument son ZIP con el texto en XML.
fn office_contains(path: &Path, needle: &[u8]) -> bool {
    // El texto ya extraído: en el XML una palabra puede estar partida entre varios trozos con
    // formato distinto («pre<w:r>supuesto»), y así se encuentra igual.
    office_text(path, MAX_CONTENT_BYTES as usize).is_some_and(|t| t.to_lowercase().contains(std::str::from_utf8(needle).unwrap_or("")))
}

/// El texto de un PDF (los escaneados no tienen texto). La librería puede fallar con PDFs raros:
/// se protege para que un archivo malo no tumbe la búsqueda.
pub fn pdf_text(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > 100 << 20 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    std::panic::catch_unwind(move || pdf_extract::extract_text_from_mem(&bytes).ok()).ok().flatten()
}

/// El texto de un documento de Word, Excel, PowerPoint u OpenDocument (hasta `max` caracteres),
/// con un salto de línea por párrafo, fila o celda.
pub fn office_text(path: &Path, max: usize) -> Option<String> {
    let f = File::open(path).ok()?;
    let mut z = zip::ZipArchive::new(std::io::BufReader::new(f)).ok()?;
    let mut parts: Vec<(usize, String)> = Vec::new();
    for i in 0..z.len() {
        let name = z.name_for_index(i).and_then(|n| n.ok()).map(|n| n.into_owned()).unwrap_or_default();
        let order = if name == "word/document.xml" || name == "xl/sharedStrings.xml" || name == "content.xml" {
            Some(0)
        } else if let Some(n) = name.strip_prefix("ppt/slides/slide").and_then(|r| r.strip_suffix(".xml")) {
            n.parse::<usize>().ok()
        } else {
            None
        };
        if let Some(o) = order {
            parts.push((o, name));
        }
    }
    parts.sort();
    let slides = parts.len() > 1;
    let mut out = String::new();
    for (k, name) in parts {
        let mut e = z.by_name(&name).ok()?;
        if e.size() > MAX_CONTENT_BYTES {
            continue;
        }
        let mut xml = String::new();
        e.read_to_string(&mut xml).ok()?;
        if slides {
            out.push_str(&format!("— Diapositiva {k} —\n"));
        }
        xml_text(&xml, &mut out);
        out.push('\n');
        if out.len() >= max {
            out.truncate(out.floor_char_boundary(max));
            break;
        }
    }
    let t = out.trim().to_string();
    (!t.is_empty()).then_some(t)
}

/// El texto de un XML de Office: sin etiquetas, con saltos de línea al cerrar párrafos.
fn xml_text(xml: &str, out: &mut String) {
    let mut rest = xml;
    while let Some(lt) = rest.find('<') {
        decode_entities(&rest[..lt], out);
        let Some(gt) = rest[lt..].find('>') else { break };
        let tag = &rest[lt + 1..lt + gt];
        let name = tag.trim_start_matches('/').split([' ', '/']).next().unwrap_or("");
        if tag.starts_with('/') && matches!(name, "w:p" | "a:p" | "text:p" | "text:h" | "si" | "table:table-row") {
            out.push('\n');
        } else if matches!(name, "w:tab" | "text:tab") || tag.starts_with('/') && name == "table:table-cell" {
            out.push('\t');
        } else if matches!(name, "w:br" | "a:br" | "text:line-break") {
            out.push('\n');
        }
        rest = &rest[lt + gt + 1..];
    }
    decode_entities(rest, out);
}

fn decode_entities(s: &str, out: &mut String) {
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i..];
        let end = after.find(';').filter(|&e| e < 10);
        let Some(e) = end else {
            out.push('&');
            rest = &after[1..];
            continue;
        };
        let ent = &after[1..e];
        match ent {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            _ => {
                let n = ent.strip_prefix("#x").and_then(|h| u32::from_str_radix(h, 16).ok()).or_else(|| ent.strip_prefix('#').and_then(|d| d.parse().ok()));
                match n.and_then(char::from_u32) {
                    Some(c) => out.push(c),
                    None => out.push_str(&after[..=e]),
                }
            }
        }
        rest = &after[e + 1..];
    }
    out.push_str(rest);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contents() {
        let dir = std::env::temp_dir().join(format!("explorador-contenido-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.txt");
        // La palabra queda partida entre dos bloques de lectura.
        let mut big = vec![b'x'; (256 << 10) - 3];
        big.extend_from_slice(b"Hola Mundo");
        std::fs::write(&a, &big).unwrap();
        assert!(file_contains(&a, "hola mundo"));
        assert!(!file_contains(&a, "adios"));
        let b = dir.join("b.bin");
        std::fs::write(&b, b"\0\0hola").unwrap();
        assert!(!file_contains(&b, "hola"));
        let c = dir.join("c.txt");
        let mut u16 = vec![0xFF, 0xFE];
        for u in "Canción en UTF-16".encode_utf16() {
            u16.extend_from_slice(&u.to_le_bytes());
        }
        std::fs::write(&c, &u16).unwrap();
        assert!(file_contains(&c, "canción en utf"));
        let d = dir.join("d.docx");
        {
            let mut z = zip::ZipWriter::new(File::create(&d).unwrap());
            z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut z, b"<w:t>Presupuesto 2025</w:t>").unwrap();
            z.finish().unwrap();
        }
        assert!(file_contains(&d, "presupuesto"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
