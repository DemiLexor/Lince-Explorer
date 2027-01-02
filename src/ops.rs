//! Cola de operaciones de archivos (copiar y mover) con progreso, pausa, cancelar y preguntas
//! cuando el destino ya existe. Una operación detrás de otra, en un hilo propio, para no pelear
//! por el disco. Cada archivo se copia con `CopyFileExW` (rápido, conserva fechas y atributos)
//! y su aviso de progreso sirve para pausar y cancelar a mitad de un archivo grande.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::win::wide::{long_path, wide};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Copy,
    Move,
}

/// Qué hacer cuando el archivo ya existe en el destino.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Conflict {
    Replace,
    Skip,
    KeepBoth,
}

#[derive(Clone, PartialEq, Debug)]
pub enum State {
    Queued,
    Counting,
    Running,
    /// Esperando a que el usuario decida qué hacer con este archivo que ya existe.
    Asking(PathBuf),
    Done,
    Cancelled,
    Failed(String),
}

impl State {
    pub fn finished(&self) -> bool {
        matches!(self, State::Done | State::Cancelled | State::Failed(_))
    }
}

pub struct Job {
    pub id: u64,
    pub kind: Kind,
    pub sources: Vec<PathBuf>,
    pub dest: PathBuf,
    /// Si no está vacío, adónde va cada origen (sincronizar); si no, `dest` + su nombre.
    pub targets: Vec<PathBuf>,
    pub total_bytes: AtomicU64,
    pub done_bytes: AtomicU64,
    pub total_files: AtomicU64,
    pub done_files: AtomicU64,
    pub current: Mutex<String>,
    pub state: Mutex<State>,
    pub paused: AtomicBool,
    cancel: AtomicBool,
    /// La respuesta a la pregunta (y si vale para todos los que queden).
    answer: Mutex<Option<(Conflict, bool)>>,
    policy: Mutex<Option<Conflict>>,
    wake: Condvar,
    /// (origen, destino real) de cada elemento de primer nivel: para deshacer.
    pub pairs: Mutex<Vec<(PathBuf, PathBuf)>>,
    pub errors: Mutex<Vec<String>>,
    pub started: Mutex<Option<Instant>>,
    pub finished_at: Mutex<Option<Instant>>,
    /// Tiempo en pausa o preguntando (no cuenta para la velocidad).
    idle: Mutex<Duration>,
}

impl Job {
    pub fn state(&self) -> State {
        self.state.lock().unwrap().clone()
    }
    pub fn pause(&self, on: bool) {
        self.paused.store(on, Ordering::Relaxed);
        self.wake.notify_all();
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.paused.store(false, Ordering::Relaxed);
        self.wake.notify_all();
    }
    pub fn answer(&self, c: Conflict, all: bool) {
        *self.answer.lock().unwrap() = Some((c, all));
        self.wake.notify_all();
    }
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
    /// Espera mientras esté en pausa. Devuelve false si se canceló.
    fn wait_if_paused(&self) -> bool {
        if self.paused.load(Ordering::Relaxed) {
            let t = Instant::now();
            let mut g = self.answer.lock().unwrap();
            while self.paused.load(Ordering::Relaxed) && !self.cancelled() {
                g = self.wake.wait_timeout(g, Duration::from_millis(200)).unwrap().0;
            }
            *self.idle.lock().unwrap() += t.elapsed();
        }
        !self.cancelled()
    }
    /// Bytes por segundo (sin contar pausas).
    pub fn speed(&self) -> f64 {
        let Some(t) = *self.started.lock().unwrap() else { return 0.0 };
        let end = self.finished_at.lock().unwrap().unwrap_or_else(Instant::now);
        let secs = (end - t).saturating_sub(*self.idle.lock().unwrap()).as_secs_f64();
        if secs < 0.3 { 0.0 } else { self.done_bytes.load(Ordering::Relaxed) as f64 / secs }
    }
    /// Lo que queda, si se puede estimar.
    pub fn remaining(&self) -> Option<Duration> {
        let s = self.speed();
        let left = self.total_bytes.load(Ordering::Relaxed).saturating_sub(self.done_bytes.load(Ordering::Relaxed));
        (s > 0.0).then(|| Duration::from_secs_f64(left as f64 / s))
    }

    fn set(&self, s: State, changed: &(dyn Fn() + Sync)) {
        *self.state.lock().unwrap() = s;
        changed();
    }

    /// Qué hacer con `target`, que ya existe: la política «para todos» o preguntar y esperar.
    fn resolve(&self, target: &Path, changed: &(dyn Fn() + Sync)) -> Option<Conflict> {
        if let Some(p) = *self.policy.lock().unwrap() {
            return Some(p);
        }
        let t = Instant::now();
        self.set(State::Asking(target.to_path_buf()), changed);
        let mut g = self.answer.lock().unwrap();
        let r = loop {
            if self.cancelled() {
                break None;
            }
            if let Some((c, all)) = g.take() {
                if all {
                    *self.policy.lock().unwrap() = Some(c);
                }
                break Some(c);
            }
            g = self.wake.wait_timeout(g, Duration::from_millis(200)).unwrap().0;
        };
        drop(g);
        *self.idle.lock().unwrap() += t.elapsed();
        self.set(State::Running, changed);
        r
    }
}

pub struct Queue {
    jobs: Mutex<Vec<Arc<Job>>>,
    wake: Condvar,
    next: AtomicU64,
    changed: Box<dyn Fn() + Send + Sync>,
}

impl Queue {
    pub fn new(changed: impl Fn() + Send + Sync + 'static) -> Arc<Queue> {
        let q = Arc::new(Queue { jobs: Mutex::new(Vec::new()), wake: Condvar::new(), next: AtomicU64::new(1), changed: Box::new(changed) });
        let w = q.clone();
        std::thread::Builder::new().name("operaciones".into()).spawn(move || w.worker()).expect("hilo de operaciones");
        q
    }

    pub fn push(&self, kind: Kind, sources: Vec<PathBuf>, dest: PathBuf) -> Arc<Job> {
        self.push_full(kind, sources, Vec::new(), dest, None)
    }

    /// Copia cada origen a su destino exacto, reemplazando lo que haya (sincronizar).
    pub fn push_sync(&self, sources: Vec<PathBuf>, targets: Vec<PathBuf>, dest: PathBuf) -> Arc<Job> {
        self.push_full(Kind::Copy, sources, targets, dest, Some(Conflict::Replace))
    }

    fn push_full(&self, kind: Kind, sources: Vec<PathBuf>, targets: Vec<PathBuf>, dest: PathBuf, policy: Option<Conflict>) -> Arc<Job> {
        let job = Arc::new(Job {
            id: self.next.fetch_add(1, Ordering::Relaxed),
            kind,
            sources,
            dest,
            targets,
            total_bytes: AtomicU64::new(0),
            done_bytes: AtomicU64::new(0),
            total_files: AtomicU64::new(0),
            done_files: AtomicU64::new(0),
            current: Mutex::new(String::new()),
            state: Mutex::new(State::Queued),
            paused: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
            answer: Mutex::new(None),
            policy: Mutex::new(policy),
            wake: Condvar::new(),
            pairs: Mutex::new(Vec::new()),
            errors: Mutex::new(Vec::new()),
            started: Mutex::new(None),
            finished_at: Mutex::new(None),
            idle: Mutex::new(Duration::ZERO),
        });
        self.jobs.lock().unwrap().push(job.clone());
        self.wake.notify_all();
        (self.changed)();
        job
    }

    pub fn jobs(&self) -> Vec<Arc<Job>> {
        self.jobs.lock().unwrap().clone()
    }

    /// Quita de la lista las terminadas.
    pub fn clear_finished(&self) {
        self.jobs.lock().unwrap().retain(|j| !j.state().finished());
    }

    pub fn active(&self) -> usize {
        self.jobs.lock().unwrap().iter().filter(|j| !j.state().finished()).count()
    }

    fn worker(&self) {
        loop {
            let job = {
                let mut g = self.jobs.lock().unwrap();
                loop {
                    if let Some(j) = g.iter().find(|j| j.state() == State::Queued) {
                        break j.clone();
                    }
                    g = self.wake.wait(g).unwrap();
                }
            };
            run(&job, &*self.changed);
        }
    }
}

/// «nombre - copia.txt», «nombre - copia (2).txt»…, como el Explorador al pegar en la misma carpeta.
pub fn copy_name(p: &Path) -> PathBuf {
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = if p.is_dir() { String::new() } else { p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default() };
    let stem = if p.is_dir() { p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default() } else { stem };
    let first = p.with_file_name(format!("{stem} - copia{ext}"));
    if !first.exists() {
        return first;
    }
    (2..).map(|n| p.with_file_name(format!("{stem} - copia ({n}){ext}"))).find(|c| !c.exists()).unwrap()
}

fn same_volume(a: &Path, b: &Path) -> bool {
    let root = |p: &Path| p.components().next().map(|c| c.as_os_str().to_string_lossy().to_lowercase());
    root(a) == root(b)
}

fn count(p: &Path, bytes: &mut u64, files: &mut u64, job: &Job) {
    if job.cancelled() {
        return;
    }
    let Ok(m) = std::fs::symlink_metadata(long_path(p)) else { return };
    if m.is_dir() {
        count_dir(p, bytes, files, job);
    } else {
        *bytes += m.len();
        *files += 1;
    }
}

/// Cuenta el contenido con `FindFirstFileExW`, que ya trae el tamaño: sin abrir cada archivo.
fn count_dir(dir: &Path, bytes: &mut u64, files: &mut u64, job: &Job) {
    let mut subdirs = Vec::new();
    let _ = crate::win::listing::for_each_raw(dir, |d| {
        let (name, is_dir, size) = raw(d);
        if is_dir {
            subdirs.push(dir.join(name));
        } else {
            *bytes += size;
            *files += 1;
        }
        !job.cancelled()
    });
    for d in subdirs {
        count_dir(&d, bytes, files, job);
    }
}

/// Nombre, si es carpeta (sin contar enlaces de carpeta, que se copian como están) y tamaño.
fn raw(d: &windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW) -> (String, bool, u64) {
    let len = d.cFileName.iter().position(|&x| x == 0).unwrap_or(260);
    let name = String::from_utf16_lossy(&d.cFileName[..len]);
    let is_dir = d.dwFileAttributes & 0x10 != 0 && d.dwFileAttributes & 0x400 == 0;
    (name, is_dir, ((d.nFileSizeHigh as u64) << 32) | d.nFileSizeLow as u64)
}

fn run(job: &Job, changed: &(dyn Fn() + Sync)) {
    *job.started.lock().unwrap() = Some(Instant::now());
    job.set(State::Counting, changed);
    let (mut bytes, mut files) = (0, 0);
    for s in &job.sources {
        count(s, &mut bytes, &mut files, job);
    }
    job.total_bytes.store(bytes, Ordering::Relaxed);
    job.total_files.store(files, Ordering::Relaxed);
    job.set(State::Running, changed);
    for (k, src) in job.sources.iter().enumerate() {
        if job.cancelled() {
            break;
        }
        let Some(name) = src.file_name() else { continue };
        if let Some(t) = job.targets.get(k) {
            if let Some(parent) = t.parent() {
                let _ = std::fs::create_dir_all(long_path(parent));
            }
            match transfer(job, src, t, changed) {
                Ok(Some(real)) => job.pairs.lock().unwrap().push((src.clone(), real)),
                Ok(None) => {}
                Err(e) => job.errors.lock().unwrap().push(e),
            }
            continue;
        }
        if job.dest.starts_with(src) {
            job.errors.lock().unwrap().push(format!("«{}» no se puede {} dentro de sí misma", name.to_string_lossy(), if job.kind == Kind::Move { "mover" } else { "copiar" }));
            continue;
        }
        let mut target = job.dest.join(name);
        if src.parent() == Some(job.dest.as_path()) {
            if job.kind == Kind::Move {
                continue; // mover a la misma carpeta: nada que hacer
            }
            target = copy_name(src);
        }
        match transfer(job, src, &target, changed) {
            Ok(Some(real)) => job.pairs.lock().unwrap().push((src.clone(), real)),
            Ok(None) => {}
            Err(e) => job.errors.lock().unwrap().push(e),
        }
    }
    *job.finished_at.lock().unwrap() = Some(Instant::now());
    let errs = job.errors.lock().unwrap().clone();
    let s = if job.cancelled() {
        State::Cancelled
    } else if errs.is_empty() {
        State::Done
    } else {
        State::Failed(if errs.len() == 1 { errs[0].clone() } else { format!("{} (y {} errores más)", errs[0], errs.len() - 1) })
    };
    job.set(s, changed);
}

/// Copia o mueve `src` a `target`. Devuelve dónde quedó (None si se saltó).
fn transfer(job: &Job, src: &Path, target: &Path, changed: &(dyn Fn() + Sync)) -> Result<Option<PathBuf>, String> {
    let meta = std::fs::symlink_metadata(long_path(src)).map_err(|e| format!("{}: {e}", src.display()))?;
    let mut target = target.to_path_buf();
    // Lo que ya existe: en carpetas se mezcla el contenido; en archivos se pregunta.
    if target.exists() && !(meta.is_dir() && target.is_dir()) {
        match job.resolve(&target, changed) {
            None => return Ok(None),
            Some(Conflict::Skip) => {
                let mut b = 0;
                let mut f = 0;
                count(src, &mut b, &mut f, job);
                job.done_bytes.fetch_add(b, Ordering::Relaxed);
                job.done_files.fetch_add(f, Ordering::Relaxed);
                return Ok(None);
            }
            Some(Conflict::KeepBoth) => target = crate::archive::free_name(&target),
            Some(Conflict::Replace) => {
                let r = if target.is_dir() { std::fs::remove_dir_all(long_path(&target)) } else { std::fs::remove_file(long_path(&target)) };
                r.map_err(|e| format!("{}: {e}", target.display()))?;
            }
        }
    }
    // Mover dentro de la misma unidad: cambiar el nombre, instantáneo.
    if job.kind == Kind::Move && same_volume(src, &target) && !target.exists() {
        *job.current.lock().unwrap() = src.file_name().unwrap_or_default().to_string_lossy().into_owned();
        std::fs::rename(long_path(src), long_path(&target)).map_err(|e| format!("{}: {e}", src.display()))?;
        // La carpeta (y lo de dentro) conserva su color, insignia e icono.
        crate::identity::renamed(src, &target);
        let mut b = 0;
        let mut f = 0;
        count(&target, &mut b, &mut f, job);
        job.done_bytes.fetch_add(b, Ordering::Relaxed);
        job.done_files.fetch_add(f, Ordering::Relaxed);
        changed();
        return Ok(Some(target));
    }
    let ok = copy_tree(job, src, &target, meta.is_dir(), changed)?;
    if !ok {
        return Ok(None);
    }
    if job.kind == Kind::Move && !job.cancelled() {
        // Mover entre unidades: se borra el origen solo si todo llegó.
        let r = if meta.is_dir() { std::fs::remove_dir_all(long_path(src)) } else { std::fs::remove_file(long_path(src)) };
        r.map_err(|e| format!("{}: {e}", src.display()))?;
        crate::identity::renamed(src, &target);
    }
    Ok(Some(target))
}

/// Hasta este tamaño un archivo va al grupo que se copia en paralelo: con archivos pequeños lo
/// que cuesta es abrir, crear y cerrar cada uno, y eso sí escala con varios hilos (hasta 17 veces
/// más rápido que el Explorador con 10.000 archivos). Los grandes van de uno en uno, que es lo
/// más rápido para el disco.
const SMALL: u64 = 8 << 20;

/// Devuelve false si se canceló a medias.
fn copy_tree(job: &Job, src: &Path, dst: &Path, is_dir: bool, changed: &(dyn Fn() + Sync)) -> Result<bool, String> {
    if !job.wait_if_paused() {
        return Ok(false);
    }
    if !is_dir {
        *job.current.lock().unwrap() = src.file_name().unwrap_or_default().to_string_lossy().into_owned();
        copy_file(job, src, dst, None)?;
        job.done_files.fetch_add(1, Ordering::Relaxed);
        changed();
        return Ok(!job.cancelled());
    }
    // 1) Recorrido: crea las carpetas, resuelve los choques y apunta qué archivos copiar.
    let mut tasks: Vec<(PathBuf, PathBuf, u64)> = Vec::new();
    if !plan(job, src, dst, &mut tasks, changed)? {
        return Ok(false);
    }
    // 2) Los pequeños, en paralelo; luego los grandes, de uno en uno.
    let (small, big): (Vec<_>, Vec<_>) = tasks.into_iter().partition(|t| t.2 <= SMALL);
    if !small.is_empty() {
        // Repartidos entre carpetas: dos hilos que escriben en la misma carpeta se esperan (NTFS
        // bloquea el índice de la carpeta al crear cada archivo). Se toman por turnos, una carpeta
        // detrás de otra, de una lista común.
        let small = interleave_by_folder(small);
        let threads = small_threads(src, dst).min(small.len());
        let next = std::sync::atomic::AtomicUsize::new(0);
        let last = Mutex::new(Instant::now());
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        let Some((from, to, size)) = small.get(k) else { return };
                        if !job.wait_if_paused() {
                            return;
                        }
                        if let Err(e) = copy_small(job, from, to, *size) {
                            job.errors.lock().unwrap().push(e);
                        }
                        job.done_files.fetch_add(1, Ordering::Relaxed);
                        // Avisar a la ventana como mucho 10 veces por segundo.
                        if let Ok(mut l) = last.try_lock()
                            && l.elapsed() > Duration::from_millis(100)
                        {
                            *l = Instant::now();
                            *job.current.lock().unwrap() = from.file_name().unwrap_or_default().to_string_lossy().into_owned();
                            changed();
                        }
                    }
                });
            }
        });
    }
    for (from, to, size) in big {
        if !job.wait_if_paused() {
            return Ok(false);
        }
        *job.current.lock().unwrap() = from.file_name().unwrap_or_default().to_string_lossy().into_owned();
        changed();
        if let Err(e) = copy_file(job, &from, &to, Some(size)) {
            job.errors.lock().unwrap().push(e);
        }
        job.done_files.fetch_add(1, Ordering::Relaxed);
    }
    changed();
    Ok(!job.cancelled())
}

/// Crea `dst` y sus subcarpetas y apunta en `tasks` los archivos de `src` que hay que copiar.
/// Si `dst` no existía, nada de dentro puede chocar y no se pregunta al disco por cada archivo.
fn plan(job: &Job, src: &Path, dst: &Path, tasks: &mut Vec<(PathBuf, PathBuf, u64)>, changed: &(dyn Fn() + Sync)) -> Result<bool, String> {
    if !job.wait_if_paused() {
        return Ok(false);
    }
    let fresh = !dst.exists();
    std::fs::create_dir_all(long_path(dst)).map_err(|e| format!("{}: {e}", dst.display()))?;
    let mut kids: Vec<(String, bool, u64)> = Vec::new();
    crate::win::listing::for_each_raw(src, |d| {
        kids.push(raw(d));
        true
    })
    .map_err(|e| format!("{}: {e:?}", src.display()))?;
    for (name, is_dir, size) in kids {
        let from = src.join(&name);
        let mut to = dst.join(&name);
        if !fresh && to.exists() && !(is_dir && to.is_dir()) {
            match job.resolve(&to, changed) {
                None => return Ok(false),
                Some(Conflict::Skip) => {
                    let (mut b, mut f) = (0, 0);
                    count(&from, &mut b, &mut f, job);
                    job.done_bytes.fetch_add(b, Ordering::Relaxed);
                    job.done_files.fetch_add(f, Ordering::Relaxed);
                    continue;
                }
                Some(Conflict::KeepBoth) => to = crate::archive::free_name(&to),
                Some(Conflict::Replace) => {
                    let r = if to.is_dir() { std::fs::remove_dir_all(long_path(&to)) } else { std::fs::remove_file(long_path(&to)) };
                    if let Err(e) = r {
                        job.errors.lock().unwrap().push(format!("{}: {e}", to.display()));
                        continue;
                    }
                }
            }
        }
        if is_dir {
            if !plan(job, &from, &to, tasks, changed)? {
                return Ok(false);
            }
        } else {
            tasks.push((from, to, size));
        }
    }
    Ok(true)
}

/// Cuántos archivos pequeños a la vez. En un disco mecánico, uno (dos ya le hacen saltar de un
/// archivo a otro); en una unidad de red, unos pocos; en un SSD, 16: crear y cerrar cada archivo
/// es lo que cuesta y escala con más hilos. Medido con 10.000 archivos de 4 KB en NVMe, 8 vueltas
/// alternadas: 16 hilos, mediana 2,42 s; 12 hilos, más irregular (2,4 a 4,0 s).
fn small_threads(src: &Path, dst: &Path) -> usize {
    let net = |p: &Path| p.to_string_lossy().starts_with(r"\\") && !p.to_string_lossy().starts_with(r"\\?\");
    if [src, dst].iter().any(|p| crate::win::drives::spinning(p) == Some(true)) {
        1
    } else if net(src) || net(dst) {
        4
    } else {
        16
    }
}

/// Ordena los archivos por turnos entre sus carpetas de destino: uno de cada carpeta, luego el
/// segundo de cada una… Así los hilos casi nunca escriben a la vez en la misma.
fn interleave_by_folder(tasks: Vec<(PathBuf, PathBuf, u64)>) -> Vec<(PathBuf, PathBuf, u64)> {
    let mut groups: Vec<Vec<(PathBuf, PathBuf, u64)>> = Vec::new();
    let mut index: std::collections::HashMap<PathBuf, usize> = std::collections::HashMap::new();
    let n = tasks.len();
    for t in tasks {
        let key = t.1.parent().map(Path::to_path_buf).unwrap_or_default();
        let g = *index.entry(key).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[g].push(t);
    }
    let mut iters: Vec<_> = groups.into_iter().map(|g| g.into_iter()).collect();
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        for it in iters.iter_mut() {
            if let Some(t) = it.next() {
                out.push(t);
            }
        }
    }
    out
}

/// Un archivo pequeño: sin aviso de progreso (Windows lo llamaría para cada uno, y la pausa se
/// mira entre archivo y archivo); los bytes se suman al terminar.
fn copy_small(job: &Job, src: &Path, dst: &Path, size: u64) -> Result<(), String> {
    use windows::Win32::Storage::FileSystem::{COPYFILE_FLAGS, CopyFileExW};
    let (s, d) = (wide(long_path(src)), wide(long_path(dst)));
    match unsafe { CopyFileExW(windows::core::PCWSTR(s.as_ptr()), windows::core::PCWSTR(d.as_ptr()), None, None, None, COPYFILE_FLAGS(0)) } {
        Ok(()) => {
            job.done_bytes.fetch_add(size, Ordering::Relaxed);
            Ok(())
        }
        Err(e) => {
            let _ = std::fs::remove_file(long_path(dst));
            Err(format!("{}: {}", src.file_name().unwrap_or_default().to_string_lossy(), e.message()))
        }
    }
}

struct Ctx<'a> {
    job: &'a Job,
    /// Bytes del archivo ya sumados a `done_bytes`.
    counted: u64,
}

unsafe extern "system" fn progress(
    _total: i64,
    transferred: i64,
    _ss: i64,
    _sbt: i64,
    _sn: u32,
    _reason: windows::Win32::Storage::FileSystem::LPPROGRESS_ROUTINE_CALLBACK_REASON,
    _h1: windows::Win32::Foundation::HANDLE,
    _h2: windows::Win32::Foundation::HANDLE,
    data: *const core::ffi::c_void,
) -> windows::Win32::Storage::FileSystem::COPYPROGRESSROUTINE_PROGRESS {
    use windows::Win32::Storage::FileSystem::{PROGRESS_CANCEL, PROGRESS_CONTINUE};
    let ctx = unsafe { &mut *(data as *mut Ctx) };
    let t = transferred.max(0) as u64;
    if t > ctx.counted {
        ctx.job.done_bytes.fetch_add(t - ctx.counted, Ordering::Relaxed);
        ctx.counted = t;
    }
    // La pausa se hace aquí mismo: Windows espera a que volvamos.
    if !ctx.job.wait_if_paused() { PROGRESS_CANCEL } else { PROGRESS_CONTINUE }
}

fn copy_file(job: &Job, src: &Path, dst: &Path, known: Option<u64>) -> Result<(), String> {
    use windows::Win32::Storage::FileSystem::{COPY_FILE_NO_BUFFERING, COPYFILE_FLAGS, CopyFileExW};
    let size = known.unwrap_or_else(|| std::fs::metadata(long_path(src)).map(|m| m.len()).unwrap_or(0));
    let (s, d) = (wide(long_path(src)), wide(long_path(dst)));
    let mut ctx = Ctx { job, counted: 0 };
    // Sin caché para los grandes (no echa de la memoria lo demás y es más rápido entre discos).
    let flags = if size > 256 << 20 { COPY_FILE_NO_BUFFERING } else { COPYFILE_FLAGS(0) };
    let r = unsafe { CopyFileExW(windows::core::PCWSTR(s.as_ptr()), windows::core::PCWSTR(d.as_ptr()), Some(progress), Some(&mut ctx as *mut Ctx as *const _), None, flags) };
    // Lo que el aviso no llegó a contar (archivos vacíos o muy pequeños).
    if r.is_ok() && size > ctx.counted {
        job.done_bytes.fetch_add(size - ctx.counted, Ordering::Relaxed);
    }
    match r {
        Ok(()) => Ok(()),
        Err(_) if job.cancelled() => {
            let _ = std::fs::remove_file(long_path(dst));
            Ok(())
        }
        Err(e) => {
            let _ = std::fs::remove_file(long_path(dst));
            Err(format!("{}: {}", src.file_name().unwrap_or_default().to_string_lossy(), e.message()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(job: &Job) -> State {
        let t = Instant::now();
        loop {
            let s = job.state();
            // Recién contestada, la pregunta tarda un instante en quitarse.
            let answered = job.answer.lock().unwrap().is_some();
            if !answered && (s.finished() || matches!(s, State::Asking(_))) || t.elapsed() > Duration::from_secs(20) {
                return s;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn copy_move_conflicts() {
        let d = std::env::temp_dir().join(format!("exr-ops-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("a/sub")).unwrap();
        std::fs::create_dir_all(d.join("b")).unwrap();
        std::fs::write(d.join("a/uno.txt"), "1").unwrap();
        std::fs::write(d.join("a/sub/dos.txt"), vec![7u8; 300_000]).unwrap();
        let q = Queue::new(|| {});

        // Copiar una carpeta entera.
        let j = q.push(Kind::Copy, vec![d.join("a")], d.join("b"));
        assert_eq!(wait(&j), State::Done);
        assert_eq!(std::fs::read(d.join("b/a/sub/dos.txt")).unwrap().len(), 300_000);
        assert_eq!(j.done_bytes.load(Ordering::Relaxed), 300_001);
        assert_eq!(j.pairs.lock().unwrap()[0], (d.join("a"), d.join("b/a")));

        // Otra vez: el archivo ya existe → pregunta; «conservar ambos» para todos.
        std::fs::write(d.join("a/uno.txt"), "nuevo").unwrap();
        let j = q.push(Kind::Copy, vec![d.join("a")], d.join("b"));
        assert!(matches!(wait(&j), State::Asking(_)));
        j.answer(Conflict::KeepBoth, true);
        assert_eq!(wait(&j), State::Done);
        assert_eq!(std::fs::read_to_string(d.join("b/a/uno (2).txt")).unwrap(), "nuevo");
        assert_eq!(std::fs::read_to_string(d.join("b/a/uno.txt")).unwrap(), "1");

        // Reemplazar.
        let j = q.push(Kind::Copy, vec![d.join("a/uno.txt")], d.join("b/a"));
        assert!(matches!(wait(&j), State::Asking(_)));
        j.answer(Conflict::Replace, false);
        assert_eq!(wait(&j), State::Done);
        assert_eq!(std::fs::read_to_string(d.join("b/a/uno.txt")).unwrap(), "nuevo");

        // Pegar en la misma carpeta: «- copia».
        let j = q.push(Kind::Copy, vec![d.join("a/uno.txt")], d.join("a"));
        assert_eq!(wait(&j), State::Done);
        assert!(d.join("a/uno - copia.txt").exists());

        // Mover (misma unidad) y una carpeta dentro de sí misma.
        let j = q.push(Kind::Move, vec![d.join("a/sub"), d.join("b")], d.join("b"));
        let s = wait(&j);
        assert!(matches!(s, State::Failed(_)), "{s:?}");
        assert!(d.join("b/sub/dos.txt").exists() && !d.join("a/sub").exists());

        // Cancelar en pausa.
        let j = q.push(Kind::Copy, vec![d.join("b/sub")], d.join("a"));
        j.pause(true);
        j.cancel();
        assert!(matches!(wait(&j), State::Cancelled | State::Done));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Una copia con nuestra cola, para alternarla con otros motores desde fuera:
    /// `EXPLORADOR_COPIA="origen|destino" cargo test --release una_copia -- --ignored --nocapture`.
    #[test]
    fn sincronizar_con_destinos_exactos() {
        let d = std::env::temp_dir().join(format!("exr-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (l, r) = (d.join("izq"), d.join("der"));
        std::fs::create_dir_all(l.join("sub/nueva")).unwrap();
        std::fs::create_dir_all(r.join("sub")).unwrap();
        std::fs::write(l.join("sub/a.txt"), "nuevo").unwrap();
        std::fs::write(r.join("sub/a.txt"), "viejo").unwrap();
        std::fs::write(l.join("sub/nueva/b.txt"), "b").unwrap();
        std::fs::write(r.join("sub/queda.txt"), "q").unwrap();
        let q = Queue::new(|| {});
        // Sin preguntar: se reemplaza; y lo que va a una carpeta que no existe, la crea.
        let j = q.push_sync(vec![l.join("sub/a.txt"), l.join("sub/nueva")], vec![r.join("sub/a.txt"), r.join("sub/nueva")], r.clone());
        assert_eq!(wait(&j), State::Done);
        assert_eq!(std::fs::read_to_string(r.join("sub/a.txt")).unwrap(), "nuevo");
        assert_eq!(std::fs::read_to_string(r.join("sub/nueva/b.txt")).unwrap(), "b");
        assert_eq!(std::fs::read_to_string(r.join("sub/queda.txt")).unwrap(), "q");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    #[ignore]
    fn una_copia() {
        let Ok(v) = std::env::var("EXPLORADOR_COPIA") else { return };
        let (src, dst) = v.split_once('|').unwrap();
        let (src, dst) = (PathBuf::from(src), PathBuf::from(dst));
        let _ = std::fs::remove_dir_all(&dst);
        std::fs::create_dir_all(&dst).unwrap();
        let q = Queue::new(|| {});
        let t = Instant::now();
        let j = q.push(Kind::Copy, vec![src], dst.clone());
        assert_eq!(wait(&j), State::Done);
        println!("COPIA {:.0}", t.elapsed().as_secs_f64() * 1000.0);
        let _ = std::fs::remove_dir_all(&dst);
    }

    /// Velocidad con 10.000 archivos pequeños frente al motor del Explorador (SHFileOperation).
    #[test]
    #[ignore]
    fn velocidad_archivos_pequenos() {
        let d = std::env::temp_dir().join(format!("exr-vel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        // 100 carpetas de 100 archivos de 4 KB.
        let src = d.join("origen");
        for k in 0..100u32 {
            let sub = src.join(format!("carpeta {k:03}"));
            std::fs::create_dir_all(&sub).unwrap();
            for n in 0..100u32 {
                let body: Vec<u8> = (0..4096u32).map(|i| ((i + n * 7 + k) % 251) as u8).collect();
                std::fs::write(sub.join(format!("archivo {n:03}.dat")), body).unwrap();
            }
        }
        let q = Queue::new(|| {});
        // Tres vueltas; vale la mediana.
        let mut runs = Vec::new();
        for r in 0..3 {
            let to = d.join(format!("a{r}"));
            std::fs::create_dir_all(&to).unwrap();
            let t = Instant::now();
            let j = q.push(Kind::Copy, vec![src.clone()], to);
            let st = wait(&j);
            assert_eq!(st, State::Done, "{:?} tras {:?}, {} archivos, errores {:?}", st, t.elapsed(), j.done_files.load(Ordering::Relaxed), j.errors.lock().unwrap().iter().take(3).collect::<Vec<_>>());
            runs.push(t.elapsed());
            assert_eq!(j.done_files.load(Ordering::Relaxed), 10_000);
            assert_eq!(j.done_bytes.load(Ordering::Relaxed), 10_000 * 4096);
        }
        eprintln!("vueltas: {runs:?}");
        runs.sort();
        let ours = runs[1];
        std::fs::create_dir_all(d.join("b")).unwrap();
        let t = Instant::now();
        crate::win::shell::file_op(crate::win::shell::FileOp::Copy, &[src.clone()], Some(&d.join("b"))).unwrap();
        let shell = t.elapsed();
        eprintln!("cola propia: {ours:?} · motor del Explorador: {shell:?} · {:.1}x", shell.as_secs_f64() / ours.as_secs_f64());
        let _ = std::fs::remove_dir_all(&d);
    }
}
