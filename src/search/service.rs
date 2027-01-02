//! Mantiene listos para buscar los índices de las unidades elegidas.
//!
//! Por unidad, un hilo: carga el índice guardado (se puede buscar al instante), arranca un
//! vigilante recursivo que anota las carpetas que cambian, recorre la unidad de nuevo con
//! prioridad de segundo plano y cambia el índice viejo por el nuevo. Después, una vez por segundo,
//! vuelve a listar las carpetas anotadas. Se guarda tras construirlo y cada 10 minutos si cambió.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use notify::{EventKind, RecursiveMode, Watcher};

use super::index::{Hit, Index, strip_root};
use crate::win::usn;
use crate::core::query::Matcher;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Primer recorrido en marcha: aún no se puede buscar.
    Building,
    /// Se puede buscar (quizá con un índice guardado que se está renovando detrás).
    Ready,
    Failed,
}

/// Los índices se cargan unos segundos después de abrir: leer cientos de MB del disco no compite
/// con la primera ventana. Una búsqueda que lo necesita antes lo pide aquí.
static WANTED: AtomicBool = AtomicBool::new(false);

/// Índice rápido (Configuración › Búsqueda): en las unidades NTFS, los cambios se siguen leyendo
/// el diario USN (no con un vigilante de la unidad entera) y los índices se rehacen desde la MFT
/// con el ayudante de [`crate::win::fastindex`]. Se lee al arrancar el servicio.
static LIVE: AtomicBool = AtomicBool::new(false);

pub fn set_live(on: bool) {
    LIVE.store(on, Ordering::Relaxed);
}
const START_DELAY: Duration = Duration::from_secs(4);

pub struct Slot {
    pub root: PathBuf,
    /// Aún esperando para cargarse (ver [`START_DELAY`]): no se muestra como «indexando».
    pub waiting: AtomicBool,
    file: PathBuf,
    index: RwLock<Option<Index>>,
    state: AtomicU8,
    /// Entradas recorridas por la construcción en marcha.
    pub progress: Arc<AtomicUsize>,
    /// Hay una construcción completa en marcha (aunque ya se pueda buscar en la guardada).
    pub rebuilding: AtomicBool,
    dirty: Mutex<HashSet<PathBuf>>,
    /// El vigilante perdió eventos: hace falta recorrer todo otra vez.
    overflow: AtomicBool,
    /// Índice guardado y soltado de la memoria por no usarse; se recarga al buscar.
    asleep: AtomicBool,
    /// Entradas del índice dormido (para la barra de estado).
    asleep_len: AtomicUsize,
    /// Las últimas entradas contadas: lo que enseña la barra de estado si el índice está ocupado.
    len_seen: AtomicUsize,
    /// Último uso, en segundos desde que arrancó el servicio.
    last_used: std::sync::atomic::AtomicU64,
    /// Marca del diario hasta la que llegó el índice al despertarlo (la recoge su hilo).
    woke: Mutex<Option<usn::Mark>>,
    wake_lock: Mutex<()>,
}

impl Slot {
    pub fn state(&self) -> State {
        match self.state.load(Ordering::Relaxed) {
            0 => State::Building,
            1 => State::Ready,
            _ => State::Failed,
        }
    }
    fn set_state(&self, s: State) {
        self.state.store(s as u8, Ordering::Relaxed);
    }
    pub fn entries(&self) -> usize {
        if self.asleep.load(Ordering::Relaxed) {
            return self.asleep_len.load(Ordering::Relaxed);
        }
        // Se llama desde la ventana en cada fotograma: nunca espera. Mientras el índice se pone al
        // día o se guarda (en un disco USB dormido puede tardar segundos), vale la última cuenta.
        match self.index.try_read() {
            Ok(g) => {
                let n = g.as_ref().map_or(0, |i| i.len());
                self.len_seen.store(n, Ordering::Relaxed);
                n
            }
            Err(_) => self.len_seen.load(Ordering::Relaxed),
        }
    }

    pub fn is_asleep(&self) -> bool {
        self.asleep.load(Ordering::Relaxed)
    }

    /// Marca el índice como usado y, si estaba dormido, lo vuelve a cargar y lo pone al día con el
    /// diario USN (lo que tarde, lo espera quien busca: ~0,1 s).
    fn touch(&self) {
        self.last_used.store(clock(), Ordering::Relaxed);
        if !self.asleep.load(Ordering::Relaxed) {
            return;
        }
        let _g = self.wake_lock.lock().unwrap_or_else(|e| e.into_inner());
        if !self.asleep.load(Ordering::Relaxed) {
            return;
        }
        // Desde aquí el vigilante vuelve a anotar cambios (y el hilo no los tira).
        self.asleep.store(false, Ordering::Relaxed);
        let now = usn::current(&self.root);
        let Some(mut ix) = Index::load(&self.file, &self.root) else {
            // Sin índice guardado: que el hilo lo reconstruya.
            self.overflow.store(true, Ordering::Relaxed);
            return;
        };
        match load_mark(&mark_file(self)).map(|m| usn::changes_since(&self.root, m, 50_000)) {
            Some(usn::Changes::Dirs(mut dirs)) => {
                dirs.sort_by_key(|d| d.components().count());
                ix.refresh_dirs(&dirs, &AtomicBool::new(false));
            }
            _ => self.overflow.store(true, Ordering::Relaxed),
        }
        *self.index.write().unwrap() = Some(ix);
        *self.woke.lock().unwrap() = now;
    }
}

/// Segundos desde la primera llamada.
fn clock() -> u64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs()
}

/// Sin búsquedas en este tiempo (segundos), el índice de una unidad se guarda y se suelta de la
/// memoria. `EXPLORADOR_REPOSO` lo cambia (para probar).
static SLEEP_SECS: AtomicU64 = AtomicU64::new(0);

/// Segundos sin buscar antes de soltar un índice (la variable EXPLORADOR_REPOSO manda, para pruebas).
fn sleep_after() -> u64 {
    if let Some(v) = std::env::var("EXPLORADOR_REPOSO").ok().and_then(|v| v.parse().ok()) {
        return v;
    }
    match SLEEP_SECS.load(Ordering::Relaxed) {
        0 => 5 * 60,
        s => s,
    }
}

/// Lo elegido en Configuración (0 = nunca soltar).
pub fn set_sleep_minutes(m: u32) {
    SLEEP_SECS.store(if m == 0 { u64::MAX / 4 } else { m as u64 * 60 }, Ordering::Relaxed);
}

pub struct Service {
    pub slots: Vec<Arc<Slot>>,
    cancel: Arc<AtomicBool>,
}

impl Service {
    pub fn start(roots: Vec<PathBuf>, dir: PathBuf) -> Service {
        let _ = std::fs::create_dir_all(&dir);
        let cancel = Arc::new(AtomicBool::new(false));
        let slots: Vec<Arc<Slot>> = roots
            .into_iter()
            .map(|root| {
                Arc::new(Slot {
                    file: index_file(&dir, &root),
                    root,
                    waiting: AtomicBool::new(true),
                    index: RwLock::new(None),
                    state: AtomicU8::new(State::Building as u8),
                    progress: Arc::new(AtomicUsize::new(0)),
                    rebuilding: AtomicBool::new(true),
                    dirty: Mutex::new(HashSet::new()),
                    overflow: AtomicBool::new(false),
                    asleep: AtomicBool::new(false),
                    asleep_len: AtomicUsize::new(0),
                    len_seen: AtomicUsize::new(0),
                    last_used: std::sync::atomic::AtomicU64::new(clock()),
                    woke: Mutex::new(None),
                    wake_lock: Mutex::new(()),
                })
            })
            .collect();
        for s in &slots {
            let s = s.clone();
            let c = cancel.clone();
            let ignore = dir.clone();
            let _ = std::thread::Builder::new()
                .name(format!("indice {}", s.root.display()))
                .spawn(move || run(s, c, ignore));
        }
        Service { slots, cancel }
    }

    /// Busca con el índice de la unidad que contiene `under`. `None` si no hay índice listo.
    pub fn search(&self, m: &Matcher, under: &Path, hidden: bool, max: usize) -> Option<Vec<Hit>> {
        WANTED.store(true, Ordering::Relaxed);
        let slot = self
            .slots
            .iter()
            .filter(|s| strip_root(under, &s.root).is_some())
            .max_by_key(|s| s.root.as_os_str().len())?;
        if slot.state() != State::Ready {
            return None;
        }
        slot.touch();
        let g = slot.index.read().ok()?;
        let ix = g.as_ref()?;
        let at_root = strip_root(under, &slot.root).is_some_and(|r| r.as_os_str().is_empty());
        ix.search(m, if at_root { None } else { Some(under) }, hidden, max)
    }

    /// Busca en todas las unidades con índice listo ("Este equipo"). `None` si ninguna lo está.
    pub fn search_all(&self, m: &Matcher, hidden: bool, max: usize) -> Option<Vec<Hit>> {
        let ready: Vec<&Arc<Slot>> = self.slots.iter().filter(|s| s.state() == State::Ready).collect();
        if ready.is_empty() {
            return None;
        }
        // Cada unidad ya devuelve lo más relevante primero; se reparten los huecos entre ellas.
        let mut out = Vec::new();
        for s in ready {
            if let Some(h) = self.search(m, &s.root, hidden, max) {
                out.extend(h);
            }
        }
        out.truncate(max);
        Some(out)
    }

    /// ¿Hay algún índice listo?
    pub fn any_ready(&self) -> bool {
        self.slots.iter().any(|s| s.state() == State::Ready)
    }

    /// ¿Hay un índice listo que cubra esta carpeta?
    pub fn covers(&self, under: &Path) -> bool {
        self.slots
            .iter()
            .any(|s| s.state() == State::Ready && strip_root(under, &s.root).is_some())
    }

    pub fn stop(&self) {
        self.cancel.store(true, Ordering::Relaxed);
        for s in &self.slots {
            if let Ok(g) = s.index.read()
                && let Some(ix) = g.as_ref()
                && ix.dirty
            {
                let _ = ix.save(&s.file);
            }
        }
    }
}

fn watch(slot: &Arc<Slot>, ignore: PathBuf) -> Option<notify::RecommendedWatcher> {
    let s = slot.clone();
    let mut w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| match res {
        Ok(ev) => {
            if ev.need_rescan() {
                s.overflow.store(true, Ordering::Relaxed);
                return;
            }
            // Solo interesan los cambios de nombres (crear, borrar, renombrar), no de contenido.
            let names_changed = matches!(
                ev.kind,
                EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(notify::event::ModifyKind::Name(_)) | EventKind::Any
            );
            if !names_changed {
                return;
            }
            let mut d = s.dirty.lock().unwrap();
            for p in ev.paths {
                if p.starts_with(&ignore) {
                    continue;
                }
                if let Some(parent) = p.parent() {
                    d.insert(parent.to_path_buf());
                }
            }
        }
        Err(_) => s.overflow.store(true, Ordering::Relaxed),
    })
    .ok()?;
    w.watch(&slot.root, RecursiveMode::Recursive).ok()?;
    Some(w)
}

/// Turnos para recorrer unidades: una cada vez y por orden de letra (C: antes que un disco USB
/// lento que haya llegado primero).
static BUILD_QUEUE: Mutex<(bool, std::collections::BTreeSet<char>)> = Mutex::new((false, std::collections::BTreeSet::new()));
static BUILD_CV: std::sync::Condvar = std::sync::Condvar::new();

struct Turn;
impl Turn {
    fn wait(letter: char) -> Turn {
        let mut q = BUILD_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        q.1.insert(letter);
        // Al abrir, se espera un poco a que se apunten todas las unidades (las que cargan su
        // índice guardado llegan más tarde que una sin índice).
        static FIRST: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        let first = *FIRST.get_or_init(Instant::now);
        while q.0 || q.1.first() != Some(&letter) || first.elapsed() < Duration::from_secs(2) {
            q = BUILD_CV.wait_timeout(q, Duration::from_millis(200)).unwrap_or_else(|e| e.into_inner()).0;
        }
        q.1.remove(&letter);
        q.0 = true;
        Turn
    }
}
impl Drop for Turn {
    fn drop(&mut self) {
        BUILD_QUEUE.lock().unwrap_or_else(|e| e.into_inner()).0 = false;
        BUILD_CV.notify_all();
    }
}

/// Devuelve al sistema la memoria libre del montón (tras un recorrido quedan muchos bloques
/// pequeños libres que Windows sigue contando como del proceso).
fn release_free_memory() {
    use windows::Win32::System::Memory::{GetProcessHeap, HEAP_FLAGS, HeapCompact};
    unsafe {
        if let Ok(h) = GetProcessHeap() {
            let _ = HeapCompact(h, HEAP_FLAGS(0));
        }
    }
}

/// La marca del diario USN guardada junto al índice: hasta dónde están aplicados los cambios.
/// El archivo del índice de una unidad: `C__.idx` para `C:\`.
fn index_file(dir: &Path, root: &Path) -> PathBuf {
    let tag: String = root.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    dir.join(format!("{tag}.idx"))
}

/// Lo que hace el ayudante con permisos de administrador (`explorador --indice-mft`): crea el
/// índice de cada unidad NTFS fija leyendo su MFT y lo deja donde lo busca el servicio, con la
/// marca del diario para seguir al día desde ahí. Devuelve un resumen por unidad.
pub fn build_from_mft(dir: &Path) -> String {
    build_from_mft_for(dir, None)
}

/// Como [`build_from_mft`], solo con las unidades de `roots` (si se dan).
pub fn build_from_mft_for(dir: &Path, roots: Option<&[PathBuf]>) -> String {
    let _ = std::fs::create_dir_all(dir);
    let mut out = String::new();
    let wanted = |r: &Path| roots.is_none_or(|rs| rs.iter().any(|x| x.as_os_str().eq_ignore_ascii_case(r.as_os_str())));
    for d in crate::win::drives::list().into_iter().filter(|d| d.kind == crate::win::drives::DriveKind::Fixed && d.total > 0 && wanted(&d.root)) {
        let t = Instant::now();
        let mark = usn::current(&d.root);
        if mark.is_none() {
            out.push_str(&format!("{}: no es NTFS, se recorre como siempre\n", d.root.display()));
            continue;
        }
        match usn::read_mft(&d.root) {
            Ok((root_frn, recs)) => {
                let ix = Index::from_mft(&d.root, root_frn, recs);
                let file = index_file(dir, &d.root);
                let mf = file.with_extension("usn");
                let _ = std::fs::remove_file(&mf);
                match ix.save(&file) {
                    Ok(()) => {
                        if let Some(m) = mark {
                            let _ = std::fs::write(&mf, format!("{:x} {}", m.journal, m.next));
                        }
                        out.push_str(&format!("{}: {} entradas en {:.1} s\n", d.root.display(), ix.len(), t.elapsed().as_secs_f32()));
                    }
                    Err(e) => out.push_str(&format!("{}: no se pudo guardar: {e}\n", d.root.display())),
                }
            }
            Err(e) => out.push_str(&format!("{}: {e}\n", d.root.display())),
        }
    }
    out
}

/// Rehace el índice de la unidad con el ayudante del índice rápido (MFT, sin preguntar nada).
/// `None` si no se puede: quien llama recorre la unidad como siempre.
fn mft_rebuild(slot: &Slot, cancel: &AtomicBool) -> Option<(Index, usn::Mark)> {
    let dir = slot.file.parent()?;
    crate::win::fastindex::run(dir, std::slice::from_ref(&slot.root), cancel).ok()?;
    let ix = Index::load(&slot.file, &slot.root)?;
    let m = load_mark(&mark_file(slot))?;
    Some((ix, m))
}

fn mark_file(slot: &Slot) -> PathBuf {
    slot.file.with_extension("usn")
}

fn load_mark(file: &Path) -> Option<usn::Mark> {
    let s = std::fs::read_to_string(file).ok()?;
    let mut it = s.split_whitespace();
    let journal = u64::from_str_radix(it.next()?, 16).ok()?;
    let next = it.next()?.parse().ok()?;
    Some(usn::Mark { journal, next })
}

/// Guarda el índice y, si se sabe, la marca del diario que le corresponde.
fn save_with_mark(slot: &Slot, ix: &mut Index, mark: Option<usn::Mark>) {
    let mf = mark_file(slot);
    // Primero se quita la marca vieja: si el índice se guarda y la marca no, al abrir se recorre
    // la unidad (lo seguro) en vez de aplicar cambios a un índice que no es el suyo.
    let _ = std::fs::remove_file(&mf);
    if ix.save(&slot.file).is_ok() {
        ix.dirty = false;
        if let Some(m) = mark {
            let _ = std::fs::write(&mf, format!("{:x} {}", m.journal, m.next));
        }
    }
}

fn run(slot: Arc<Slot>, cancel: Arc<AtomicBool>, ignore: PathBuf) {
    crate::win::shell::below_normal_thread();
    let since = Instant::now();
    while since.elapsed() < START_DELAY && !WANTED.load(Ordering::Relaxed) {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    slot.waiting.store(false, Ordering::Relaxed);
    // Hasta dónde del diario están aplicados los cambios en el índice en memoria.
    let mut applied = usn::current(&slot.root);
    let mut full = true;
    if let Some(mut ix) = Index::load(&slot.file, &slot.root) {
        // Lo que cambió con la aplicación cerrada, según el diario de NTFS: si se sabe, basta con
        // volver a listar esas carpetas y no hace falta recorrer la unidad entera.
        if let (Some(m), Some(_)) = (load_mark(&mark_file(&slot)), applied)
            && let usn::Changes::Dirs(mut dirs) = usn::changes_since(&slot.root, m, 50_000)
        {
            dirs.sort_by_key(|d| d.components().count());
            ix.refresh_dirs(&dirs, &cancel);
            full = false;
        }
        *slot.index.write().unwrap() = Some(ix);
        slot.set_state(State::Ready);
    }
    // Con el índice rápido y diario en la unidad, el diario sustituye al vigilante.
    let live = LIVE.load(Ordering::Relaxed) && applied.is_some();
    let _watcher = if live { None } else { watch(&slot, ignore.clone()) };
    // Hasta dónde se ha leído el diario (solo con `live`).
    let mut read_mark = applied;

    let mut last_save = Instant::now();
    // La marca de hace una vuelta: lo anterior a ella ya lo ha avisado el vigilante seguro.
    let mut prev = applied;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        if full || slot.overflow.swap(false, Ordering::Relaxed) {
            slot.rebuilding.store(true, Ordering::Relaxed);
            slot.progress.store(0, Ordering::Relaxed);
            let before = usn::current(&slot.root);
            // Una unidad cada vez: con todas a la vez se suman los picos de memoria de cada
            // recorrido (el índice viejo sigue en uso mientras se hace el nuevo).
            let mut from_mft = None;
            let built = {
                let letter = slot.root.to_string_lossy().chars().next().unwrap_or('Z').to_ascii_uppercase();
                let _turn = Turn::wait(letter);
                match live.then(|| mft_rebuild(&slot, &cancel)).flatten() {
                    Some((ix, m)) => {
                        from_mft = Some(m);
                        Some(ix)
                    }
                    None => Index::build(&slot.root, &cancel, &slot.progress),
                }
            };
            release_free_memory();
            match built {
                Some(fresh) if from_mft.is_some() => {
                    // Ya guardado por el ayudante con su marca: lo posterior lo dirá el diario.
                    applied = from_mft;
                    prev = from_mft;
                    read_mark = from_mft;
                    last_save = Instant::now();
                    *slot.index.write().unwrap() = Some(fresh);
                    slot.set_state(State::Ready);
                    release_free_memory();
                }
                Some(mut fresh) => {
                    // Lo que cambie durante el recorrido lo recoge el vigilante (o el diario).
                    applied = before;
                    prev = before;
                    read_mark = before;
                    save_with_mark(&slot, &mut fresh, applied);
                    last_save = Instant::now();
                    // El viejo se suelta aquí.
                    *slot.index.write().unwrap() = Some(fresh);
                    slot.set_state(State::Ready);
                    release_free_memory();
                }
                None if cancel.load(Ordering::Relaxed) => return,
                None => {
                    if slot.state() != State::Ready {
                        slot.set_state(State::Failed);
                    }
                }
            }
            slot.rebuilding.store(false, Ordering::Relaxed);
            full = false;
        }

        // Recién despertado por una búsqueda: el índice está al día hasta esa marca.
        if let Some(m) = slot.woke.lock().unwrap().take() {
            applied = Some(m);
            prev = Some(m);
            read_mark = Some(m);
            last_save = Instant::now();
        }
        if slot.asleep.load(Ordering::Relaxed) {
            // Dormido: lo que cambie lo dirá el diario al despertar.
            slot.dirty.lock().unwrap().clear();
            std::thread::sleep(Duration::from_secs(1));
            continue;
        }
        // Sin uso un rato: se guarda con su marca y se suelta (solo con diario, que permite
        // ponerlo al día al volver).
        if applied.is_some()
            && slot.state() == State::Ready
            && clock().saturating_sub(slot.last_used.load(Ordering::Relaxed)) > sleep_after()
            && let Ok(mut g) = slot.index.write()
            && let Some(ix) = g.as_mut()
        {
            if ix.dirty {
                save_with_mark(&slot, ix, applied);
            } else if let Some(m) = applied {
                let _ = std::fs::write(mark_file(&slot), format!("{:x} {}", m.journal, m.next));
            }
            if !ix.dirty {
                slot.asleep_len.store(ix.len(), Ordering::Relaxed);
                slot.asleep.store(true, Ordering::Relaxed);
                *g = None;
                drop(g);
                release_free_memory();
                continue;
            }
        }

        let now = if live { None } else { usn::current(&slot.root) };
        // Con el índice rápido, el diario dice qué carpetas volver a listar.
        let mut read_to = None;
        if live && let Some(m) = read_mark {
            match usn::changes_from(&slot.root, m, 50_000) {
                (usn::Changes::Dirs(dirs), next) => {
                    let mut d = slot.dirty.lock().unwrap();
                    d.extend(dirs.into_iter().filter(|p| !p.starts_with(&ignore)));
                    read_to = Some(next);
                }
                // El diario dio la vuelta o cambió: hay que rehacer el índice (desde la MFT).
                (usn::Changes::Unknown, _) => slot.overflow.store(true, Ordering::Relaxed),
            }
        }
        // Solo con el índice cargado: si se está despertando, los cambios esperan a la vuelta siguiente.
        // Lo lento (listar las carpetas en el disco) se hace sin bloquear el índice: solo se bloquea
        // un momento para saber qué listar y otro para aplicarlo. Así una búsqueda nunca espera a
        // un disco USB que se está despertando. (Solo este hilo cambia el índice mientras tanto.)
        let dirs: Vec<PathBuf> = std::mem::take(&mut *slot.dirty.lock().unwrap()).into_iter().collect();
        if !dirs.is_empty() {
            let mut targets = match slot.index.read() {
                Ok(g) => g.as_ref().map(|ix| ix.refresh_targets(&dirs)).unwrap_or_default(),
                Err(_) => Vec::new(),
            };
            while !targets.is_empty() && !cancel.load(Ordering::Relaxed) {
                let lists = crate::search::index::list_targets(std::mem::take(&mut targets), &cancel);
                let Ok(mut g) = slot.index.write() else { break };
                let Some(ix) = g.as_mut() else { break };
                // Las carpetas nuevas se listan en la vuelta siguiente (también sin bloquear).
                targets = ix.apply_listings(lists);
            }
        }
        if live {
            // Lo leído del diario ya está aplicado.
            if read_to.is_some() {
                read_mark = read_to;
                applied = read_to;
            }
        } else {
            // Todo lo anterior a la marca de la vuelta pasada ya llegó por el vigilante y está aplicado.
            if prev.is_some() && applied.is_some() {
                applied = prev;
            }
            prev = now;
        }
        if last_save.elapsed() > Duration::from_secs(600)
            && let Ok(mut g) = slot.index.write()
            && let Some(ix) = g.as_mut()
            && ix.dirty
        {
            save_with_mark(&slot, ix, applied);
            last_save = Instant::now();
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    /// El índice rápido sigue los cambios con el diario USN, sin vigilante.
    /// `cargo test -- --ignored live_usn_service --nocapture`
    #[test]
    #[ignore]
    fn live_usn_service() {
        let base = std::env::temp_dir().join(format!("lince-vivo-{}", std::process::id()));
        let root = base.join("raiz");
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::write(root.join("sub").join("viejo.txt"), "x").unwrap();
        set_live(true);
        WANTED.store(true, Ordering::Relaxed);
        let svc = Service::start(vec![root.clone()], base.join("indices"));
        let find = |q: &str| -> Option<usize> {
            let m = Matcher::new(q).unwrap();
            svc.search(&m, &root, true, 100).map(|h| h.len())
        };
        let wait = |q: &str, want: usize| {
            let t = Instant::now();
            while t.elapsed() < Duration::from_secs(10) {
                if find(q) == Some(want) {
                    return t.elapsed();
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            panic!("«{q}»: se esperaban {want}, hay {:?}", find(q));
        };
        wait("viejo", 1);
        std::fs::write(root.join("sub").join("nuevo-vivo.txt"), "x").unwrap();
        println!("creado visto en {:?}", wait("nuevo-vivo", 1));
        std::fs::create_dir_all(root.join("sub").join("hondo").join("mas")).unwrap();
        std::fs::write(root.join("sub").join("hondo").join("mas").join("dentro-vivo.txt"), "x").unwrap();
        println!("hondo visto en {:?}", wait("dentro-vivo", 1));
        std::fs::rename(root.join("sub").join("nuevo-vivo.txt"), root.join("sub").join("renombrado-vivo.txt")).unwrap();
        wait("renombrado-vivo", 1);
        wait("nuevo-vivo", 0);
        std::fs::remove_file(root.join("sub").join("viejo.txt")).unwrap();
        println!("borrado visto en {:?}", wait("viejo", 0));
        svc.stop();
        set_live(false);
        std::thread::sleep(Duration::from_millis(300));
        let _ = std::fs::remove_dir_all(&base);
    }
}
