//! Qué nombres coinciden con lo que se escribe en la búsqueda.
//!
//! - Varias palabras: tienen que aparecer todas ("factura 2024"). Entre comillas, una frase.
//! - `*` y `?` son comodines sobre el nombre entero ("*.pdf", "foto??.jpg").
//! - `a|b`: cualquiera de las dos. `-palabra` excluye.
//! - `ext:pdf,docx`, `tipo:imagen`, `re:^IMG_\d+` (expresión regular sobre el nombre).
//! - Filtros que no son del nombre (ver [`Query`]): `tamaño:>10mb`, `fecha:semana`,
//!   `ruta:proyectos`, `contiene:"texto"`.
//! - No distingue mayúsculas ni acentos ("cancion" encuentra "Canción").
//!
//! Los nombres ASCII (la mayoría) se comparan sin reservar memoria: es lo que hace que buscar en
//! millones de nombres tarde milisegundos.

use std::path::Path;

use crate::core::entry::Entry;

#[derive(Debug, Clone)]
enum Term {
    Contains(Vec<u8>),
    Glob(Vec<u8>),
    Not(Vec<u8>),
    Ext(Vec<String>),
    /// Cualquiera de estas (`a|b`).
    Any(Vec<Vec<u8>>),
    Regex(regex::Regex),
}

#[derive(Debug, Clone)]
pub struct Matcher {
    terms: Vec<Term>,
    /// Texto de la primera palabra, para ordenar por relevancia.
    first: Vec<u8>,
    /// `Some(true)`: solo carpetas; `Some(false)`: solo archivos.
    dirs: Option<bool>,
}

/// Tipos de archivo para `tipo:`. La clave es el principio de la palabra (así valen plurales).
pub const KINDS: &[(&str, &str, &[&str])] = &[
    ("imag", "Imágenes", &["jpg", "jpeg", "png", "gif", "bmp", "webp", "tif", "tiff", "heic", "heif", "avif", "ico", "svg", "raw", "cr2", "nef", "arw", "dng", "psd"]),
    ("foto", "Fotos", &["jpg", "jpeg", "png", "heic", "heif", "webp", "raw", "cr2", "nef", "arw", "dng"]),
    ("vid", "Vídeos", &["mp4", "mkv", "avi", "mov", "wmv", "webm", "m4v", "flv", "mpg", "mpeg", "m2ts", "mts", "3gp"]),
    ("aud", "Audio", &["mp3", "wav", "flac", "aac", "ogg", "opus", "m4a", "wma", "aiff", "mid", "midi"]),
    ("mus", "Música", &["mp3", "flac", "aac", "ogg", "opus", "m4a", "wma", "wav"]),
    ("doc", "Documentos", &["pdf", "doc", "docx", "odt", "rtf", "txt", "md", "xls", "xlsx", "ods", "csv", "ppt", "pptx", "odp", "epub", "pages", "key", "numbers"]),
    ("pdf", "PDF", &["pdf"]),
    ("hoja", "Hojas de cálculo", &["xls", "xlsx", "xlsm", "ods", "csv", "tsv", "numbers"]),
    ("pres", "Presentaciones", &["ppt", "pptx", "odp", "key"]),
    ("text", "Texto", &["txt", "md", "log", "ini", "cfg", "conf", "csv", "json", "xml", "yaml", "yml", "toml"]),
    ("cod", "Código", &["rs", "c", "h", "cpp", "hpp", "cs", "java", "kt", "py", "js", "ts", "jsx", "tsx", "go", "rb", "php", "swift", "lua", "sh", "ps1", "bat", "html", "css", "scss", "sql", "vue", "svelte"]),
    ("compr", "Comprimidos", &["zip", "7z", "rar", "tar", "gz", "tgz", "bz2", "xz", "zst", "iso", "cab"]),
    ("ejec", "Programas", &["exe", "msi", "bat", "cmd", "ps1", "com", "appx", "msix"]),
    ("prog", "Programas", &["exe", "msi", "bat", "cmd", "ps1", "com", "appx", "msix"]),
    ("fuent", "Fuentes", &["ttf", "otf", "woff", "woff2", "fon"]),
    ("3d", "Modelos 3D", &["obj", "fbx", "blend", "stl", "gltf", "glb", "3ds", "max", "ma", "mb", "usd", "usdz"]),
];

/// `tipo:` → extensiones, o `Err(Some(dir))` para carpeta/archivo, o `Err(None)` si no se conoce.
pub fn kind_exts(word: &str) -> Result<&'static [&'static str], Option<bool>> {
    let w = fold(word);
    if w.starts_with("carp") || w.starts_with("dir") || w.starts_with("folder") {
        return Err(Some(true));
    }
    if w.starts_with("arch") || w == "file" || w == "files" {
        return Err(Some(false));
    }
    let en = match w.as_str() {
        x if x.starts_with("image") || x.starts_with("pic") => "imag",
        x if x.starts_with("video") || x.starts_with("movie") => "vid",
        x if x.starts_with("music") || x.starts_with("song") => "mus",
        x if x.starts_with("archive") => "compr",
        x if x.starts_with("code") || x.starts_with("source") => "cod",
        x if x.starts_with("exec") || x.starts_with("app") => "ejec",
        x if x.starts_with("font") => "fuent",
        x if x.starts_with("sheet") => "hoja",
        x => x,
    };
    KINDS.iter().find(|(k, ..)| en.starts_with(k) || (en.len() >= 3 && k.starts_with(en))).map(|(_, _, e)| *e).ok_or(None)
}

impl Matcher {
    /// `None` si no hay nada que buscar en el nombre (los filtros de [`Query`] se ignoran).
    pub fn new(pattern: &str) -> Option<Matcher> {
        Query::parse(pattern).map(|q| q.name).filter(|m| !m.is_all())
    }

    /// Coincide con todo.
    pub fn all() -> Matcher {
        Matcher { terms: Vec::new(), first: Vec::new(), dirs: None }
    }

    /// ¿Coincide con cualquier nombre (sin palabras ni tipo)?
    pub fn is_all(&self) -> bool {
        self.terms.is_empty() && self.dirs.is_none()
    }

    /// `Some(true)` si solo busca carpetas, `Some(false)` si solo archivos.
    pub fn wants_dir(&self) -> Option<bool> {
        self.dirs
    }

    fn word(&mut self, raw: &str) {
        if let Some(e) = raw.strip_prefix("ext:") {
            let exts: Vec<String> = e
                .split(',')
                .map(|x| x.trim_start_matches('.').to_lowercase())
                .filter(|x| !x.is_empty())
                .collect();
            if !exts.is_empty() {
                self.terms.push(Term::Ext(exts));
            }
            return;
        }
        if let Some(n) = raw.strip_prefix('-').filter(|n| !n.is_empty()) {
            self.terms.push(Term::Not(fold(n).into_bytes()));
            return;
        }
        let f = fold(raw).into_bytes();
        if f.contains(&b'|') {
            let alts: Vec<Vec<u8>> = f.split(|&c| c == b'|').filter(|a| !a.is_empty()).map(|a| a.to_vec()).collect();
            if !alts.is_empty() {
                self.terms.push(Term::Any(alts));
            }
        } else if f.contains(&b'*') || f.contains(&b'?') {
            self.terms.push(Term::Glob(f));
        } else {
            self.terms.push(Term::Contains(f));
        }
    }

    fn finish(&mut self) {
        self.first = self
            .terms
            .iter()
            .find_map(|t| match t {
                Term::Contains(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
    }

    pub fn matches(&self, name: &str) -> bool {
        if name.is_ascii() {
            self.matches_folded(name, name.as_bytes(), true)
        } else {
            let f = fold(name);
            self.matches_folded(name, f.as_bytes(), false)
        }
    }

    /// Como [`matches`](Self::matches), comprobando también carpeta/archivo.
    pub fn matches_kind(&self, name: &str, is_dir: bool) -> bool {
        self.dirs.is_none_or(|d| d == is_dir) && self.matches(name)
    }

    /// `ascii_raw`: el nombre está tal cual (falta pasarlo a minúsculas al comparar).
    fn matches_folded(&self, orig: &str, name: &[u8], ascii_raw: bool) -> bool {
        self.terms.iter().all(|t| match t {
            Term::Contains(p) => contains(name, p, ascii_raw),
            Term::Not(p) => !contains(name, p, ascii_raw),
            Term::Glob(p) => glob(name, p, ascii_raw),
            Term::Any(ps) => ps.iter().any(|p| contains(name, p, ascii_raw)),
            Term::Regex(r) => r.is_match(orig),
            Term::Ext(exts) => {
                let ext = match name.iter().rposition(|&c| c == b'.') {
                    Some(i) if i > 0 => &name[i + 1..],
                    _ => &[][..],
                };
                exts.iter().any(|e| eq_ci(ext, e.as_bytes(), ascii_raw))
            }
        })
    }

    /// Relevancia de un nombre que ya coincide: 0 = igual, 1 = empieza por, 2 = empieza una
    /// palabra, 3 = en medio.
    pub fn rank(&self, name: &str) -> u8 {
        if self.first.is_empty() {
            return 3;
        }
        let owned;
        let (n, raw) = if name.is_ascii() {
            (name.as_bytes(), true)
        } else {
            owned = fold(name);
            (owned.as_bytes(), false)
        };
        let p = &self.first[..];
        let stem_len = n.iter().rposition(|&c| c == b'.').filter(|&i| i > 0).unwrap_or(n.len());
        if eq_ci(&n[..stem_len], p, raw) || eq_ci(n, p, raw) {
            return 0;
        }
        if n.len() >= p.len() && eq_ci(&n[..p.len()], p, raw) {
            return 1;
        }
        for i in 1..n.len() {
            let prev = n[i - 1];
            if matches!(prev, b' ' | b'_' | b'-' | b'.' | b'(' | b'[')
                && n.len() - i >= p.len()
                && eq_ci(&n[i..i + p.len()], p, raw)
            {
                return 2;
            }
        }
        3
    }
}

// --- Búsqueda avanzada: filtros que no dependen solo del nombre ---

/// Una búsqueda completa: el nombre (lo que puede resolver el índice) y los filtros que hay que
/// comprobar después en cada candidato.
#[derive(Debug, Clone)]
pub struct Query {
    pub name: Matcher,
    /// Tamaño en bytes, `[min, max]` (solo archivos).
    pub size: Option<(u64, u64)>,
    /// Modificado entre `[desde, hasta)`, milisegundos Unix.
    pub date: Option<(i64, i64)>,
    /// Trozos que deben aparecer en la ruta completa (en minúsculas y sin acentos).
    pub path: Vec<String>,
    /// Texto que debe aparecer dentro del archivo.
    pub content: Option<String>,
    /// Filtros que no se entendieron (se avisa en la interfaz).
    pub errors: Vec<String>,
}

/// Claves de filtro reconocidas y su nombre canónico.
pub fn filter_key(k: &str) -> Option<&'static str> {
    Some(match fold(k).as_str() {
        "tipo" | "kind" | "type" | "clase" => "tipo",
        "tamaño" | "tamano" | "tam" | "size" | "peso" => "tamaño",
        "fecha" | "modificado" | "mod" | "date" | "modified" | "cambiado" => "fecha",
        "ruta" | "path" | "en" | "dentro" => "ruta",
        "contiene" | "content" | "texto" | "text" | "grep" => "contiene",
        "re" | "regex" | "regexp" => "re",
        "ext" => "ext",
        _ => return None,
    })
}

/// Separa en palabras respetando las comillas (`contiene:"dos palabras"`, `"frase exacta"`).
pub fn tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut had = false;
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                had = true;
            }
            c if c.is_whitespace() && !quoted => {
                if had || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                had = false;
            }
            c => cur.push(c),
        }
    }
    if had || !cur.is_empty() {
        out.push(cur);
    }
    out.retain(|t| !t.is_empty());
    out
}

impl Query {
    /// `None` si no hay nada que buscar.
    pub fn parse(pattern: &str) -> Option<Query> {
        let mut q = Query { name: Matcher::all(), size: None, date: None, path: Vec::new(), content: None, errors: Vec::new() };
        let mut any = false;
        for tok in tokens(pattern) {
            any = true;
            let (key, val) = match tok.split_once(':') {
                Some((k, v)) if k.len() > 1 => match filter_key(k) {
                    Some(k) => (k, v.to_string()),
                    None => {
                        q.name.word(&tok);
                        continue;
                    }
                },
                _ => {
                    q.name.word(&tok);
                    continue;
                }
            };
            if val.is_empty() {
                continue;
            }
            match key {
                "ext" => q.name.word(&tok),
                "tipo" => match kind_exts(&val) {
                    Ok(exts) => q.name.terms.push(Term::Ext(exts.iter().map(|e| e.to_string()).collect())),
                    Err(Some(d)) => q.name.dirs = Some(d),
                    Err(None) => q.errors.push(format!("tipo:{val}")),
                },
                "tamaño" => match parse_size(&val) {
                    Some(r) => q.size = Some(r),
                    None => q.errors.push(format!("tamaño:{val}")),
                },
                "fecha" => match parse_date(&val, chrono::Local::now()) {
                    Some(r) => q.date = Some(r),
                    None => q.errors.push(format!("fecha:{val}")),
                },
                "ruta" => q.path.push(fold(&val.replace('/', "\\"))),
                "contiene" => q.content = Some(val),
                "re" => match regex::RegexBuilder::new(&val).case_insensitive(true).size_limit(1 << 20).build() {
                    Ok(r) => q.name.terms.push(Term::Regex(r)),
                    Err(_) => q.errors.push(format!("re:{val}")),
                },
                _ => {}
            }
        }
        if q.size.is_some() || q.content.is_some() {
            // El tamaño y el contenido son de archivos.
            q.name.dirs.get_or_insert(false);
        }
        q.name.finish();
        any.then_some(q)
    }

    /// ¿Hace falta el tamaño o la fecha de cada candidato?
    pub fn needs_meta(&self) -> bool {
        self.size.is_some() || self.date.is_some()
    }

    /// ¿Hay algo más que el nombre?
    pub fn is_advanced(&self) -> bool {
        self.needs_meta() || !self.path.is_empty() || self.content.is_some()
    }

    pub fn matches_meta(&self, e: &Entry) -> bool {
        if let Some((lo, hi)) = self.size {
            if e.is_dir() || e.size < lo || e.size > hi {
                return false;
            }
        }
        if let Some((from, to)) = self.date {
            if e.modified < from || e.modified >= to {
                return false;
            }
        }
        true
    }

    pub fn matches_path(&self, full: &Path) -> bool {
        if self.path.is_empty() {
            return true;
        }
        let f = fold(&full.to_string_lossy());
        self.path.iter().all(|p| f.contains(p.as_str()))
    }
}

const KB: u64 = 1024;

fn size_value(s: &str) -> Option<u64> {
    let s = s.trim().to_lowercase().replace(',', ".");
    let split = s.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(s.len());
    let (num, unit) = s.split_at(split);
    let n: f64 = num.parse().ok()?;
    let mul = match unit.trim() {
        "" | "b" | "bytes" => 1,
        "k" | "kb" | "kib" => KB,
        "m" | "mb" | "mib" => KB * KB,
        "g" | "gb" | "gib" => KB * KB * KB,
        "t" | "tb" | "tib" => KB * KB * KB * KB,
        _ => return None,
    };
    Some((n * mul as f64) as u64)
}

/// `>10mb`, `<500k`, `>=1g`, `1mb..10mb`, `10mb` (al menos) o palabras como `grande`.
pub fn parse_size(v: &str) -> Option<(u64, u64)> {
    let w = fold(v);
    let words: &[(&str, u64, u64)] = &[
        ("vaci", 0, 0),
        ("empty", 0, 0),
        ("diminut", 0, 16 * KB),
        ("tiny", 0, 16 * KB),
        ("pequen", 0, KB * KB),
        ("small", 0, KB * KB),
        ("median", KB * KB, 128 * KB * KB),
        ("medium", KB * KB, 128 * KB * KB),
        ("grand", 128 * KB * KB, KB * KB * KB),
        ("large", 128 * KB * KB, KB * KB * KB),
        ("enorm", KB * KB * KB, 4 * KB * KB * KB),
        ("huge", KB * KB * KB, 4 * KB * KB * KB),
        ("gigant", 4 * KB * KB * KB, u64::MAX),
    ];
    if let Some(&(_, lo, hi)) = words.iter().find(|(k, ..)| w.starts_with(k)) {
        return Some((lo, hi));
    }
    if let Some((a, b)) = w.split_once("..") {
        let lo = if a.is_empty() { 0 } else { size_value(a)? };
        let hi = if b.is_empty() { u64::MAX } else { size_value(b)? };
        return Some((lo, hi));
    }
    if let Some(x) = w.strip_prefix(">=") {
        return Some((size_value(x)?, u64::MAX));
    }
    if let Some(x) = w.strip_prefix("<=") {
        return Some((0, size_value(x)?));
    }
    if let Some(x) = w.strip_prefix('>') {
        return Some((size_value(x)?.saturating_add(1), u64::MAX));
    }
    if let Some(x) = w.strip_prefix('<') {
        return Some((0, size_value(x)?.saturating_sub(1)));
    }
    if let Some(x) = w.strip_prefix('=') {
        let n = size_value(x)?;
        return Some((n, n));
    }
    Some((size_value(&w)?, u64::MAX))
}

/// Periodo `[inicio, fin)` de `2024`, `2024-05`, `2024-05-03`, `hoy`, `ayer` (milisegundos).
fn period(v: &str, now: chrono::DateTime<chrono::Local>) -> Option<(i64, i64)> {
    use chrono::{Duration, NaiveDate, TimeZone};
    let local = |d: NaiveDate| -> Option<i64> {
        chrono::Local.from_local_datetime(&d.and_hms_opt(0, 0, 0)?).earliest().map(|t| t.timestamp_millis())
    };
    let today = now.date_naive();
    let w = fold(v);
    let w = w.as_str();
    let now_ms = now.timestamp_millis();
    const DAY: i64 = 86_400_000;
    let days = |n: i64| Some((now_ms - n * DAY, i64::MAX));
    match w {
        "hoy" | "today" => return Some((local(today)?, i64::MAX)),
        "ayer" | "yesterday" => return Some((local(today - Duration::days(1))?, local(today)?)),
        "semana" | "week" | "estasemana" => return days(7),
        "mes" | "month" | "estemes" => return days(30),
        "ano" | "año" | "year" | "esteano" => return days(365),
        _ => {}
    }
    // 7d, 3s (semanas), 2m (meses), 1a (años), 12h
    if let Some(unit) = w.chars().last().filter(|c| c.is_alphabetic()) {
        if let Ok(n) = w[..w.len() - unit.len_utf8()].parse::<i64>() {
            return match unit {
                'h' => Some((now_ms - n * 3_600_000, i64::MAX)),
                'd' => days(n),
                's' | 'w' => days(7 * n),
                'm' => days(30 * n),
                'a' | 'y' => days(365 * n),
                _ => None,
            };
        }
    }
    let parts: Vec<&str> = w.split(['-', '/', '.']).collect();
    let num = |s: &str| s.parse::<u32>().ok();
    match parts.as_slice() {
        [y] if y.len() == 4 => {
            let y = num(y)? as i32;
            Some((local(NaiveDate::from_ymd_opt(y, 1, 1)?)?, local(NaiveDate::from_ymd_opt(y + 1, 1, 1)?)?))
        }
        [y, m] if y.len() == 4 => {
            let (y, m) = (num(y)? as i32, num(m)?);
            let start = NaiveDate::from_ymd_opt(y, m, 1)?;
            let end = if m == 12 { NaiveDate::from_ymd_opt(y + 1, 1, 1)? } else { NaiveDate::from_ymd_opt(y, m + 1, 1)? };
            Some((local(start)?, local(end)?))
        }
        [a, b, c] => {
            // 2024-05-03 o 03/05/2024 (día/mes/año, como se escribe en español).
            let (y, m, d) = if a.len() == 4 { (num(a)?, num(b)?, num(c)?) } else { (num(c)?, num(b)?, num(a)?) };
            let d0 = NaiveDate::from_ymd_opt(y as i32, m, d)?;
            Some((local(d0)?, local(d0 + Duration::days(1))?))
        }
        _ => None,
    }
}

/// `hoy`, `ayer`, `semana`, `mes`, `año`, `7d`, `2024`, `2024-05`, `>2024-01-15`, `<2023`,
/// `2024-01..2024-03`.
pub fn parse_date(v: &str, now: chrono::DateTime<chrono::Local>) -> Option<(i64, i64)> {
    let v = v.trim();
    if let Some((a, b)) = v.split_once("..") {
        let from = if a.is_empty() { i64::MIN } else { period(a, now)?.0 };
        let to = if b.is_empty() { i64::MAX } else { period(b, now)?.1 };
        return Some((from, to));
    }
    if let Some(x) = v.strip_prefix(">=") {
        return Some((period(x, now)?.0, i64::MAX));
    }
    if let Some(x) = v.strip_prefix("<=") {
        return Some((i64::MIN, period(x, now)?.1));
    }
    if let Some(x) = v.strip_prefix('>') {
        return Some((period(x, now)?.1.min(now.timestamp_millis()), i64::MAX));
    }
    if let Some(x) = v.strip_prefix('<') {
        return Some((i64::MIN, period(x, now)?.0));
    }
    period(v, now)
}

/// Pone (o quita, con `value` vacío) el filtro `key:` en el texto de búsqueda, conservando lo demás.
pub fn set_filter(query: &str, key: &str, value: &str) -> String {
    let mut out: Vec<String> = tokens(query)
        .into_iter()
        .filter(|t| t.split_once(':').and_then(|(k, _)| filter_key(k)) != Some(key))
        .map(quote_value)
        .collect();
    if !value.is_empty() {
        out.push(quote_value(format!("{key}:{value}")));
    }
    out.join(" ")
}

/// `contiene:dos palabras` → `contiene:"dos palabras"`.
fn quote_value(t: String) -> String {
    let t = t.trim_matches('"').to_string();
    if !t.contains(char::is_whitespace) {
        return t;
    }
    match t.split_once(':') {
        Some((k, v)) if filter_key(k).is_some() => format!("{k}:\"{v}\""),
        _ => format!("\"{t}\""),
    }
}

/// El valor del filtro `key:` en el texto de búsqueda.
pub fn get_filter(query: &str, key: &str) -> Option<String> {
    tokens(query).into_iter().find_map(|t| {
        let (k, v) = t.split_once(':')?;
        (filter_key(k) == Some(key)).then(|| v.to_string())
    })
}

#[inline]
fn lower(c: u8, raw: bool) -> u8 {
    if raw { c.to_ascii_lowercase() } else { c }
}

#[inline]
fn eq_ci(a: &[u8], b: &[u8], raw: bool) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| lower(x, raw) == y)
}

/// Subcadena sin distinguir mayúsculas (el patrón ya está en minúsculas).
fn contains(hay: &[u8], needle: &[u8], raw: bool) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > hay.len() {
        return false;
    }
    let first = needle[0];
    let last = hay.len() - needle.len();
    let mut i = 0;
    while i <= last {
        if lower(hay[i], raw) == first && eq_ci(&hay[i + 1..i + needle.len()], &needle[1..], raw) {
            return true;
        }
        i += 1;
    }
    false
}

/// Comodines `*` (cualquier cosa) y `?` (una letra) sobre el nombre entero.
fn glob(name: &[u8], pat: &[u8], raw: bool) -> bool {
    let (mut n, mut p) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while n < name.len() {
        if p < pat.len() && (pat[p] == b'?' || pat[p] == lower(name[n], raw)) {
            n += 1;
            p += 1;
        } else if p < pat.len() && pat[p] == b'*' {
            star = Some(p);
            p += 1;
            mark = n;
        } else if let Some(s) = star {
            p = s + 1;
            mark += 1;
            n = mark;
        } else {
            return false;
        }
    }
    while p < pat.len() && pat[p] == b'*' {
        p += 1;
    }
    p == pat.len()
}

/// Minúsculas y sin acentos (la ñ se conserva).
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        for l in c.to_lowercase() {
            out.push(match l {
                'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
                'é' | 'è' | 'ë' | 'ê' => 'e',
                'í' | 'ì' | 'ï' | 'î' => 'i',
                'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
                'ú' | 'ù' | 'ü' | 'û' => 'u',
                'ç' => 'c',
                other => other,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(p: &str, n: &str) -> bool {
        Matcher::new(p).unwrap().matches(n)
    }

    #[test]
    fn words_and_case() {
        assert!(m("factura", "Factura_2024.pdf"));
        assert!(m("factura 2024", "2024 - FACTURA luz.pdf"));
        assert!(!m("factura 2023", "Factura_2024.pdf"));
    }

    #[test]
    fn accents() {
        assert!(m("cancion", "Canción favorita.mp3"));
        assert!(m("CANCIÓN", "cancion.mp3"));
        assert!(!m("cancion", "canon.mp3"));
    }

    #[test]
    fn globs_ext_not() {
        assert!(m("*.pdf", "informe.PDF"));
        assert!(!m("*.pdf", "informe.pdf.txt"));
        assert!(m("foto??.jpg", "Foto12.jpg"));
        assert!(m("ext:jpg,png", "a.PNG"));
        assert!(!m("ext:jpg", "a.jpeg"));
        assert!(m("informe -borrador", "informe final.docx"));
        assert!(!m("informe -borrador", "informe BORRADOR.docx"));
    }

    #[test]
    fn ranking() {
        let q = Matcher::new("foto").unwrap();
        assert_eq!(q.rank("foto.jpg"), 0);
        assert_eq!(q.rank("Fotos viaje"), 1);
        assert_eq!(q.rank("mis fotos"), 2);
        assert_eq!(q.rank("telefoto"), 3);
    }

    #[test]
    fn advanced_filters() {
        let q = Query::parse("informe tipo:pdf tamaño:>1mb").unwrap();
        assert!(q.name.matches("Informe anual.PDF"));
        assert!(!q.name.matches("informe.docx"));
        assert_eq!(q.size, Some((KB * KB + 1, u64::MAX)));
        assert_eq!(q.name.wants_dir(), Some(false));
        let q = Query::parse("tipo:carpeta proy").unwrap();
        assert_eq!(q.name.wants_dir(), Some(true));
        let q = Query::parse("contiene:\"hola mundo\" ext:txt").unwrap();
        assert_eq!(q.content.as_deref(), Some("hola mundo"));
        let q = Query::parse("\"informe final\"").unwrap();
        assert!(q.name.matches("El informe final.docx"));
        assert!(!q.name.matches("informe_final.docx"));
        assert!(m("foto|imagen", "imagen1.png"));
        assert!(!m("foto|imagen", "video.mp4"));
        assert!(m("re:^img_\\d+\\.jpg$", "IMG_0042.jpg"));
        assert!(!m("re:^img_\\d+\\.jpg$", "xIMG_0042.jpg"));
        let q = Query::parse("tamaño:abc tipo:nada").unwrap();
        assert_eq!(q.errors.len(), 2);
        // Solo filtros: coincide con cualquier nombre.
        let q = Query::parse("fecha:hoy").unwrap();
        assert!(q.name.is_all() && Matcher::new("fecha:hoy").is_none());
        let q = Query::parse("ruta:fotos/2024 x").unwrap();
        assert!(q.matches_path(Path::new("D:\\Fotos\\2024\\x.jpg")));
        assert!(!q.matches_path(Path::new("D:\\Fotos\\2023\\x.jpg")));
    }

    #[test]
    fn sizes_and_dates() {
        assert_eq!(parse_size("<500k"), Some((0, 500 * KB - 1)));
        assert_eq!(parse_size("1mb..10mb"), Some((KB * KB, 10 * KB * KB)));
        assert_eq!(parse_size("1,5 gb").map(|r| r.0), Some(1536 * KB * KB));
        assert_eq!(parse_size("vacío"), Some((0, 0)));
        assert_eq!(parse_size("grande"), Some((128 * KB * KB, KB * KB * KB)));
        use chrono::TimeZone;
        let now = chrono::Local.with_ymd_and_hms(2026, 12, 30, 15, 0, 0).unwrap();
        let ms = |y, m, d| chrono::Local.with_ymd_and_hms(y, m, d, 0, 0, 0).unwrap().timestamp_millis();
        assert_eq!(parse_date("2024", now), Some((ms(2024, 1, 1), ms(2025, 1, 1))));
        assert_eq!(parse_date("2024-02", now), Some((ms(2024, 2, 1), ms(2024, 3, 1))));
        assert_eq!(parse_date("03/05/2024", now), Some((ms(2024, 5, 3), ms(2024, 5, 4))));
        assert_eq!(parse_date("hoy", now), Some((ms(2026, 12, 30), i64::MAX)));
        assert_eq!(parse_date("ayer", now), Some((ms(2026, 12, 29), ms(2026, 12, 30))));
        assert_eq!(parse_date(">2024", now), Some((ms(2025, 1, 1), i64::MAX)));
        assert_eq!(parse_date("<2024-06", now), Some((i64::MIN, ms(2024, 6, 1))));
        assert_eq!(parse_date("2023..2024-03", now), Some((ms(2023, 1, 1), ms(2024, 4, 1))));
        assert_eq!(parse_date("7d", now).map(|r| r.0), Some(now.timestamp_millis() - 7 * 86_400_000));
        assert!(parse_date("mañana", now).is_none());
    }

    #[test]
    fn edit_filters() {
        assert_eq!(set_filter("factura tipo:pdf", "tipo", "imagen"), "factura tipo:imagen");
        assert_eq!(set_filter("factura tipo:pdf", "tipo", ""), "factura");
        assert_eq!(set_filter("factura", "contiene", "dos palabras"), "factura contiene:\"dos palabras\"");
        assert_eq!(get_filter("a size:>1mb", "tamaño").as_deref(), Some(">1mb"));
        assert_eq!(tokens("a \"b c\" d:\"e f\""), vec!["a", "b c", "d:e f"]);
    }
}
