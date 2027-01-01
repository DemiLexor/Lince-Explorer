//! Reglas automáticas: «lo que llegue a Descargas, si es .pdf, a Documentos\PDF». Mientras el
//! explorador está abierto (o en segundo plano) se vigilan las carpetas de las reglas y cada
//! archivo nuevo, cuando termina de llegar (deja de crecer y nadie lo tiene abierto), se mueve o
//! se copia a donde diga la primera regla que encaje. También se pueden aplicar a lo que ya hay.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub on: bool,
    /// La carpeta que se vigila (solo lo que cae directamente en ella, no en sus subcarpetas).
    pub folder: PathBuf,
    /// Extensiones separadas por comas o espacios («pdf, docx»); vacío = cualquier archivo.
    pub types: String,
    /// Solo si el nombre contiene esto (sin distinguir mayúsculas); vacío = cualquier nombre.
    pub name_has: String,
    /// A dónde va. Admite variables (`%USERPROFILE%`) y `{año}`, `{mes}` y `{ext}`, que se
    /// cambian por los del archivo: `Documentos\PDF\{año}` (también `{year}` y `{month}`).
    pub dest: PathBuf,
    /// Copiar en vez de mover.
    pub copy: bool,
}

impl Default for Rule {
    fn default() -> Self {
        Rule { on: true, folder: PathBuf::new(), types: String::new(), name_has: String::new(), dest: PathBuf::new(), copy: false }
    }
}

/// Lo que dejan a medias los navegadores y programas de descarga: se espera al nombre final.
const PARTIAL: &[&str] = &["crdownload", "part", "partial", "download", "opdownload", "tmp", "!ut", "bc!", "aria2"];

impl Rule {
    pub fn exts(&self) -> Vec<String> {
        self.types.split([',', ' ', ';']).map(|s| s.trim().trim_start_matches("*.").trim_start_matches('.').to_lowercase()).filter(|s| !s.is_empty()).collect()
    }

    /// ¿Está completa para usarse?
    pub fn valid(&self) -> bool {
        self.folder.is_dir() && !self.dest.as_os_str().is_empty()
    }

    pub fn matches(&self, file: &Path) -> bool {
        let Some(name) = file.file_name().map(|n| n.to_string_lossy().to_lowercase()) else { return false };
        let ext = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let exts = self.exts();
        (exts.is_empty() || exts.contains(&ext)) && (self.name_has.trim().is_empty() || name.contains(&self.name_has.trim().to_lowercase()))
    }

    /// La carpeta de destino para `file`, con las variables ya cambiadas. Relativa = dentro de
    /// la carpeta vigilada.
    pub fn dest_for(&self, file: &Path) -> PathBuf {
        let when = std::fs::metadata(file).and_then(|m| m.modified()).map(chrono::DateTime::<chrono::Local>::from).unwrap_or_else(|_| chrono::Local::now());
        let ext = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_else(|| "sin extensión".into());
        let s = crate::app::expand_env(&self.dest.to_string_lossy())
            .replace("{año}", &when.format("%Y").to_string())
            .replace("{ano}", &when.format("%Y").to_string())
            .replace("{mes}", &when.format("%m").to_string())
            .replace("{year}", &when.format("%Y").to_string())
            .replace("{month}", &when.format("%m").to_string())
            .replace("{ext}", &ext);
        let p = PathBuf::from(s);
        if p.is_relative() { self.folder.join(p) } else { p }
    }

    /// Una descripción corta: «.pdf, .docx → Documentos\PDF».
    pub fn describe(&self) -> String {
        let what = if self.exts().is_empty() { "Todo".to_string() } else { self.exts().iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(", ") };
        let name = if self.name_has.trim().is_empty() { String::new() } else { format!(" con «{}»", self.name_has.trim()) };
        format!("{what}{name} {} {}", if self.copy { "se copia a" } else { "→" }, self.dest.display())
    }
}

/// ¿Se puede tocar ya? Un archivo normal (no oculto ni a medio descargar) que nadie tiene abierto.
fn ready(file: &Path) -> bool {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    let Ok(m) = std::fs::metadata(file) else { return false };
    let name = file.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let ext = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // Oculto (2) o de sistema (4): desktop.ini, los temporales de Office (~$…).
    if !m.is_file() || m.file_attributes() & 0x6 != 0 || name.starts_with("~$") || name.starts_with('.') || PARTIAL.contains(&ext.as_str()) {
        return false;
    }
    // Sin compartir nada: falla si otro programa aún lo tiene abierto (sigue escribiéndolo).
    std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(file).is_ok()
}

/// La primera regla activa que encaja con `file`.
pub fn rule_for<'a>(rules: &'a [Rule], file: &Path) -> Option<&'a Rule> {
    let dir = file.parent()?;
    rules.iter().find(|r| r.on && r.valid() && same(&r.folder, dir) && r.matches(file))
}

/// Aplica la primera regla que encaje con `file`, si ya se puede. Devuelve (origen, destino,
/// copiado) si se movió o copió.
pub fn apply_one(rules: &[Rule], file: &Path) -> Option<Result<(PathBuf, PathBuf, bool), String>> {
    let rule = rule_for(rules, file)?;
    if !ready(file) {
        return None;
    }
    let dir = file.parent()?;
    let dest_dir = rule.dest_for(file);
    if same(&dest_dir, dir) {
        return None;
    }
    let name = file.file_name()?;
    // Copiar otra vez lo que ya se copió no hace falta.
    if rule.copy && std::fs::metadata(dest_dir.join(name)).is_ok_and(|m| std::fs::metadata(file).is_ok_and(|f| f.len() == m.len())) {
        return None;
    }
    Some((|| {
        std::fs::create_dir_all(&dest_dir).map_err(|e| format!("{}: {e}", dest_dir.display()))?;
        let to = crate::archive::free_name(&dest_dir.join(name));
        if rule.copy {
            std::fs::copy(file, &to).map_err(|e| e.to_string())?;
        } else if std::fs::rename(file, &to).is_err() {
            // Otra unidad: copiar y borrar el original.
            std::fs::copy(file, &to).map_err(|e| e.to_string())?;
            std::fs::remove_file(file).map_err(|e| e.to_string())?;
        }
        Ok((file.to_path_buf(), to, rule.copy))
    })())
}

fn same(a: &Path, b: &Path) -> bool {
    let n = |p: &Path| p.to_string_lossy().trim_end_matches('\\').to_lowercase();
    n(a) == n(b)
}

/// Aplica las reglas a lo que ya hay en sus carpetas.
pub fn apply_existing(rules: &[Rule]) -> Vec<Result<(PathBuf, PathBuf, bool), String>> {
    let mut out = Vec::new();
    let mut seen = Vec::new();
    for r in rules.iter().filter(|r| r.on && r.valid()) {
        if seen.iter().any(|d: &PathBuf| same(d, &r.folder)) {
            continue;
        }
        seen.push(r.folder.clone());
        let Ok(rd) = std::fs::read_dir(&r.folder) else { continue };
        for e in rd.flatten() {
            if let Some(res) = apply_one(rules, &e.path()) {
                out.push(res);
            }
        }
    }
    out
}

// --- Organizar una carpeta de golpe ---

/// Categorías para «Organizar por tipo» (lo que no encaja va por su extensión).
const CATEGORIES: &[(&str, &[&str])] = &[
    ("Imágenes", &["jpg", "jpeg", "png", "gif", "webp", "heic", "heif", "bmp", "tif", "tiff", "svg", "ico", "avif", "raw", "cr2", "nef", "arw", "dng", "psd", "ai", "xcf"]),
    ("Vídeos", &["mp4", "mov", "mkv", "avi", "webm", "wmv", "flv", "m4v", "mpg", "mpeg", "3gp", "ts"]),
    ("Música", &["mp3", "wav", "flac", "m4a", "ogg", "opus", "aac", "wma", "aiff", "mid", "midi"]),
    ("Documentos", &["pdf", "doc", "docx", "odt", "rtf", "txt", "md", "xls", "xlsx", "ods", "csv", "ppt", "pptx", "odp", "epub", "pages", "numbers", "key"]),
    ("Comprimidos", &["zip", "rar", "7z", "tar", "gz", "tgz", "xz", "bz2", "iso", "lvault"]),
    ("Instaladores", &["exe", "msi", "msix", "appx", "appxbundle", "bat", "cmd", "ps1"]),
    ("Modelos 3D", &["stl", "3mf", "obj", "fbx", "glb", "gltf", "blend", "step", "stp", "gcode", "dae", "ply"]),
    ("Código", &["rs", "py", "js", "ts", "jsx", "tsx", "html", "htm", "css", "scss", "json", "xml", "yml", "yaml", "toml", "c", "cpp", "h", "hpp", "cs", "java", "kt", "go", "php", "rb", "swift", "lua", "sql", "sh"]),
    ("Fuentes", &["ttf", "otf", "woff", "woff2"]),
];

/// La carpeta de `file` al organizar: su extensión («pdf») o su categoría («Documentos»).
pub fn organize_folder(file: &Path, by_category: bool) -> String {
    let ext = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if by_category && let Some((name, _)) = CATEGORIES.iter().find(|(_, exts)| exts.contains(&ext.as_str())) {
        return name.to_string();
    }
    if ext.is_empty() { "Sin extensión".into() } else { ext }
}

/// Qué se movería al organizar `dir`: cada archivo suelto (no carpetas, ni ocultos, ni a medio
/// descargar, ni abiertos) a una subcarpeta por tipo. Devuelve (origen, destino) con nombres libres.
pub fn organize_plan(dir: &Path, by_category: bool) -> Vec<(PathBuf, PathBuf)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| ready(p)).collect();
    files.sort();
    let mut taken: std::collections::HashSet<String> = std::collections::HashSet::new();
    files
        .into_iter()
        .filter_map(|f| {
            let sub = dir.join(organize_folder(&f, by_category));
            let name = f.file_name()?.to_string_lossy().into_owned();
            let mut to = crate::archive::free_name(&sub.join(&name));
            let mut n = 2;
            while !taken.insert(to.to_string_lossy().to_lowercase()) {
                let (stem, ext) = match name.rfind('.') {
                    Some(i) if i > 0 => (&name[..i], &name[i..]),
                    _ => (name.as_str(), ""),
                };
                to = crate::archive::free_name(&sub.join(format!("{stem} ({n}){ext}")));
                n += 1;
            }
            Some((f, to))
        })
        .collect()
}

/// Mueve según el plan. Devuelve lo movido (para deshacerlo) y los errores.
pub fn organize(plan: &[(PathBuf, PathBuf)]) -> (Vec<(PathBuf, PathBuf)>, Vec<String>) {
    let mut done = Vec::new();
    let mut errors = Vec::new();
    for (from, to) in plan {
        let r = to.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| if to.exists() { Err(std::io::Error::other("ya existe")) } else { std::fs::rename(from, to) });
        match r {
            Ok(()) => done.push((from.clone(), to.clone())),
            Err(e) => errors.push(format!("{}: {e}", from.file_name().unwrap_or_default().to_string_lossy())),
        }
    }
    (done, errors)
}

/// Vigila las carpetas de las reglas. Al soltarlo deja de vigilar.
pub struct Watcher {
    _w: Option<notify::RecommendedWatcher>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Empieza a vigilar. `done` recibe cada archivo movido o copiado (o el error).
pub fn watch(rules: Vec<Rule>, done: impl Fn(Result<(PathBuf, PathBuf, bool), String>) + Send + 'static) -> Option<Watcher> {
    use notify::Watcher as _;
    let active: Vec<Rule> = rules.into_iter().filter(|r| r.on && r.valid()).collect();
    if active.is_empty() {
        return None;
    }
    let (tx, rx) = crossbeam_channel::unbounded::<PathBuf>();
    let mut w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(ev) = res
            && matches!(ev.kind, notify::EventKind::Create(_) | notify::EventKind::Modify(_) | notify::EventKind::Any)
        {
            for p in ev.paths {
                let _ = tx.send(p);
            }
        }
    })
    .ok()?;
    let mut folders: Vec<PathBuf> = Vec::new();
    for r in &active {
        if !folders.iter().any(|f| same(f, &r.folder)) && w.watch(&r.folder, notify::RecursiveMode::NonRecursive).is_ok() {
            folders.push(r.folder.clone());
        }
    }
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let s = stop.clone();
    std::thread::Builder::new()
        .name("reglas".into())
        .spawn(move || {
            // Cada archivo visto: último tamaño y desde cuándo no cambia.
            let mut pending: HashMap<PathBuf, (u64, Instant)> = HashMap::new();
            while !s.load(std::sync::atomic::Ordering::Relaxed) {
                while let Ok(p) = rx.try_recv() {
                    pending.entry(p).or_insert((u64::MAX, Instant::now()));
                }
                let now = Instant::now();
                pending.retain(|p, (size, since)| {
                    let Ok(m) = std::fs::metadata(p) else { return false };
                    if !m.is_file() {
                        return false;
                    }
                    if m.len() != *size {
                        *size = m.len();
                        *since = now;
                        return true;
                    }
                    // Dos segundos sin crecer; si sigue abierto, se vuelve a mirar (hasta una hora).
                    if now.duration_since(*since) < Duration::from_secs(2) {
                        return true;
                    }
                    if rule_for(&active, p).is_none() {
                        return false;
                    }
                    match apply_one(&active, p) {
                        Some(r) => {
                            done(r);
                            false
                        }
                        // Aún abierto (descargándose, copiándose): se vuelve a mirar, hasta una hora.
                        None => now.duration_since(*since) < Duration::from_secs(3600),
                    }
                });
                let _ = rx.recv_timeout(Duration::from_millis(if pending.is_empty() { 1000 } else { 500 })).map(|p| pending.entry(p).or_insert((u64::MAX, Instant::now())));
            }
        })
        .ok()?;
    Some(Watcher { _w: Some(w), stop })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn organize_folder_by_type() {
        let d = std::env::temp_dir().join(format!("exr-organizar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("Ya/carpeta")).unwrap();
        for n in ["a.pdf", "B.PDF", "web.html", "foto.jpg", "LEEME", "x.crdownload", "desktop.ini"] {
            std::fs::write(d.join(n), n).unwrap();
        }
        std::fs::create_dir_all(d.join("pdf")).unwrap();
        std::fs::write(d.join("pdf/a.pdf"), "ya estaba").unwrap();
        let plan = organize_plan(&d, false);
        // Ni carpetas ni lo que está a medio descargar; desktop.ini es un archivo normal aquí.
        assert_eq!(plan.len(), 6, "{plan:?}");
        let (done, errors) = organize(&plan);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(done.len(), 6);
        assert_eq!(std::fs::read_to_string(d.join("pdf/a (2).pdf")).unwrap(), "a.pdf");
        assert!(d.join("pdf/B.PDF").is_file() && d.join("html/web.html").is_file() && d.join("jpg/foto.jpg").is_file());
        assert!(d.join("Sin extensión/LEEME").is_file() && d.join("x.crdownload").is_file());
        // Por categoría.
        std::fs::write(d.join("c.docx"), "c").unwrap();
        std::fs::write(d.join("m.stl"), "m").unwrap();
        let plan = organize_plan(&d, true);
        assert!(plan.iter().any(|(_, t)| t.ends_with("Documentos/c.docx")) && plan.iter().any(|(_, t)| t.ends_with("Modelos 3D/m.stl")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn rules() {
        let d = std::env::temp_dir().join(format!("exr-reglas-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let down = d.join("Descargas");
        std::fs::create_dir_all(&down).unwrap();
        for n in ["factura.PDF", "foto.jpg", "foto2.JPEG", "nota.txt", "video.mp4.crdownload", "informe.pdf"] {
            std::fs::write(down.join(n), n).unwrap();
        }
        std::fs::write(d.join("Descargas/informe.pdf"), "otro").unwrap();
        std::fs::create_dir_all(d.join("Docs/PDF")).unwrap();
        // Ya hay un «informe.pdf» en el destino: el nuevo se llama «informe (2).pdf».
        std::fs::write(d.join("Docs/PDF/informe.pdf"), "viejo").unwrap();
        let rules = vec![
            Rule { folder: down.clone(), types: ".pdf".into(), dest: d.join("Docs/PDF"), ..Default::default() },
            Rule { folder: down.clone(), types: "jpg, jpeg png".into(), dest: PathBuf::from(r"Imágenes\{ext}"), copy: true, ..Default::default() },
            Rule { on: false, folder: down.clone(), types: "txt".into(), dest: d.join("Textos"), ..Default::default() },
        ];
        assert_eq!(rules[1].exts(), ["jpg", "jpeg", "png"]);
        let res: Vec<_> = apply_existing(&rules).into_iter().map(Result::unwrap).collect();
        assert_eq!(res.len(), 4, "{res:?}");
        assert!(d.join("Docs/PDF/factura.PDF").is_file() && !down.join("factura.PDF").exists());
        assert_eq!(std::fs::read_to_string(d.join("Docs/PDF/informe (2).pdf")).unwrap(), "otro");
        // Copiar: el original se queda; ruta relativa = dentro de la vigilada.
        assert!(down.join("Imágenes/jpg/foto.jpg").is_file() && down.join("foto.jpg").is_file());
        assert!(down.join("Imágenes/jpeg/foto2.JPEG").is_file());
        // Apagada y a medio descargar: no se tocan.
        assert!(down.join("nota.txt").is_file() && down.join("video.mp4.crdownload").is_file());
        // Lo vigilado: un archivo nuevo se mueve solo.
        let (tx, rx) = crossbeam_channel::unbounded();
        let w = watch(rules.clone(), move |r| {
            let _ = tx.send(r);
        })
        .unwrap();
        std::thread::sleep(Duration::from_millis(300));
        std::fs::write(down.join("nuevo.pdf"), "n").unwrap();
        let got = rx.recv_timeout(Duration::from_secs(15)).unwrap().unwrap();
        assert_eq!(got.1, d.join("Docs/PDF").join("nuevo.pdf"));
        assert!(!down.join("nuevo.pdf").exists());
        drop(w);
        let _ = std::fs::remove_dir_all(&d);
    }
}
