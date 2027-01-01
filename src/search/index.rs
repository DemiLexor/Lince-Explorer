//! Índice de nombres de una unidad entera: buscar en él tarda milisegundos donde recorrer el
//! disco tarda minutos.
//!
//! **Estructura**: un nodo por archivo o carpeta en arreglos
//! paralelos — carpeta padre, id de nombre y atributos: 9 bytes por entrada. Cada nombre distinto
//! se guarda una sola vez (en un disco típico hay 10 veces más entradas que nombres distintos).
//! El nodo 0 es la raíz.
//!
//! **Construcción**: recorrido en paralelo con prioridad de CPU baja, sin entrar en puntos de
//! reanálisis (enlaces). Cada hilo reserva un rango de ids y deja su listado; al final se colocan.
//!
//! **Búsqueda**: primero se comprueba cada nombre distinto una vez, luego se recogen las entradas
//! que lo llevan; las dos fases en todos los núcleos. Una entrada cuenta si ninguna carpeta por
//! encima fue borrada (ni está oculta, si no se piden ocultos): borrar una carpeta no obliga a
//! tocar su contenido.
//!
//! **Al día**: [`Index::refresh_dirs`] vuelve a listar las carpetas que cambiaron y las compara
//! por nombre con lo indexado: lo que ya no está se marca borrado y lo nuevo se añade.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use rayon::prelude::*;

use crate::core::entry::{ATTR_DIRECTORY, ATTR_HIDDEN, ATTR_REPARSE};
use crate::core::query::Matcher;
use crate::win::listing::for_each_raw;

const NONE: u32 = u32::MAX;
pub const DIR: u8 = 1;
pub const HIDDEN: u8 = 2;
pub const REPARSE: u8 = 4;
pub const REMOVED: u8 = 128;

/// Carpetas del sistema que nadie busca y que solo darían errores o ruido.
const SKIPPED: &[&str] = &["$Recycle.Bin", "System Volume Information", "$WinREAgent", "Config.Msi", "$SysReset"];

// --- Hash rápido (FxHash) para tablas internas: SipHash es 3-4 veces más lento aquí. ---
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl Hasher for Fx {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut v = [0u8; 8];
            v[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(v));
        }
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.write_u64(i as u64)
    }
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.write_u64(i as u64)
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.write_u64(i as u64)
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}
pub type FxBuild = BuildHasherDefault<Fx>;

fn key_hash(name: &str) -> u64 {
    let mut h = Fx::default();
    if name.is_ascii() {
        for b in name.bytes() {
            h.write_u8(b.to_ascii_lowercase());
        }
    } else {
        h.write(name.to_lowercase().as_bytes());
    }
    h.finish()
}

fn same_name(a: &str, b: &str) -> bool {
    if a.is_ascii() && b.is_ascii() {
        a.eq_ignore_ascii_case(b)
    } else {
        a.to_lowercase() == b.to_lowercase()
    }
}

fn flags_of(attrs: u32) -> u8 {
    let mut f = 0;
    if attrs & ATTR_DIRECTORY != 0 {
        f |= DIR;
    }
    if attrs & ATTR_HIDDEN != 0 {
        f |= HIDDEN;
    }
    if attrs & ATTR_REPARSE != 0 {
        f |= REPARSE;
    }
    f
}

#[inline]
fn enters(f: u8, name: &str) -> bool {
    f & DIR != 0 && f & REPARSE == 0 && !SKIPPED.iter().any(|s| s.eq_ignore_ascii_case(name))
}

/// Hace sitio para `extra` más sin duplicar la capacidad (lo que hace `Vec` por defecto): tras
/// cargar, los vectores están justos y el primer archivo nuevo costaría decenas de MB. Crecen un
/// 3 % cada vez; los cambios al índice son pocos, así que copiar de vez en cuando no se nota.
#[inline]
fn grow<T>(v: &mut Vec<T>, extra: usize) {
    if v.len() + extra > v.capacity() {
        v.reserve_exact((v.len() / 32).max(4096).max(extra));
    }
}

/// Tabla de nombres: cada nombre una vez, UTF-8, uno tras otro.
#[derive(Default)]
struct Names {
    text: Vec<u8>,
    ends: Vec<u32>,
}

impl Names {
    fn get(&self, i: u32) -> &str {
        let i = i as usize;
        let start = if i == 0 { 0 } else { self.ends[i - 1] as usize };
        // Solo se guardan cadenas válidas: el texto es UTF-8 por construcción.
        unsafe { std::str::from_utf8_unchecked(&self.text[start..self.ends[i] as usize]) }
    }
    fn push(&mut self, s: &str) -> u32 {
        grow(&mut self.text, s.len());
        grow(&mut self.ends, 1);
        self.text.extend_from_slice(s.as_bytes());
        self.ends.push(self.text.len() as u32);
        (self.ends.len() - 1) as u32
    }
    fn len(&self) -> usize {
        self.ends.len()
    }
}

pub struct Index {
    root: PathBuf,
    parent: Vec<u32>,
    name: Vec<u32>,
    flags: Vec<u8>,
    names: Names,
    /// Carpetas por (padre, hash del nombre en minúsculas), para resolver rutas al instante.
    dirs: HashMap<(u32, u64), u32, FxBuild>,
    /// Se modificó desde que se guardó.
    pub dirty: bool,
}

/// Resultado de una búsqueda.
pub struct Hit {
    pub path: PathBuf,
}

struct Chunk {
    base: u32,
    parent: u32,
    text: String,
    ends: Vec<u32>,
    flags: Vec<u8>,
}

struct Build<'a> {
    next: AtomicU32,
    chunks: Mutex<Vec<Chunk>>,
    cancel: &'a AtomicBool,
    progress: &'a AtomicUsize,
}

fn walk<'s>(s: &rayon::Scope<'s>, b: &'s Build<'s>, dir: PathBuf, id: u32) {
    if b.cancel.load(Ordering::Relaxed) {
        return;
    }
    let mut c = Chunk { base: 0, parent: id, text: String::new(), ends: Vec::new(), flags: Vec::new() };
    let mut subdirs: Vec<usize> = Vec::new();
    let _ = for_each_raw(&dir, |d| {
        let len = d.cFileName.iter().position(|&x| x == 0).unwrap_or(260);
        let name = String::from_utf16_lossy(&d.cFileName[..len]);
        let f = flags_of(d.dwFileAttributes);
        if enters(f, &name) {
            subdirs.push(c.ends.len());
        }
        c.text.push_str(&name);
        c.ends.push(c.text.len() as u32);
        c.flags.push(f);
        true
    });
    let n = c.ends.len();
    if n == 0 {
        return;
    }
    c.base = b.next.fetch_add(n as u32, Ordering::Relaxed);
    b.progress.fetch_add(n, Ordering::Relaxed);
    for k in subdirs {
        let start = if k == 0 { 0 } else { c.ends[k - 1] as usize };
        let child = dir.join(&c.text[start..c.ends[k] as usize]);
        let cid = c.base + k as u32;
        s.spawn(move |s| walk(s, b, child, cid));
    }
    b.chunks.lock().unwrap().push(c);
}

/// Lo que hay ahora en una carpeta indexada (ver [`Index::refresh_targets`]).
pub struct Listed {
    id: u32,
    path: PathBuf,
    /// Nombre en minúsculas → (nombre, banderas). `None` si no se pudo listar.
    entries: Option<HashMap<String, (String, u8)>>,
    exists: bool,
}

/// Lista esas carpetas en el disco. Es lo lento (un disco USB dormido tarda segundos en
/// contestar), así que se hace **sin** tener el índice bloqueado: mientras, se sigue buscando.
pub fn list_targets(targets: Vec<(u32, PathBuf)>, cancel: &AtomicBool) -> Vec<Listed> {
    let mut out = Vec::with_capacity(targets.len());
    for (id, path) in targets {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let mut fresh: HashMap<String, (String, u8)> = HashMap::new();
        let res = for_each_raw(&path, |e| {
            let len = e.cFileName.iter().position(|&x| x == 0).unwrap_or(260);
            let name = String::from_utf16_lossy(&e.cFileName[..len]);
            fresh.insert(name.to_lowercase(), (name, flags_of(e.dwFileAttributes)));
            true
        });
        let (entries, exists) = match res {
            Ok(()) => (Some(fresh), true),
            Err(_) => (None, path.exists()),
        };
        out.push(Listed { id, path, entries, exists });
    }
    out
}

impl Index {
    /// Entradas indexadas (incluidas las borradas aún no compactadas).
    pub fn len(&self) -> usize {
        self.parent.len()
    }

    /// Recorre `root` entero. `None` si se canceló.
    pub fn build(root: &Path, cancel: &AtomicBool, progress: &AtomicUsize) -> Option<Index> {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, 8);
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(|i| format!("indice-{i}"))
            .start_handler(|_| crate::win::shell::below_normal_thread())
            .build()
            .ok()?;
        let b = Build { next: AtomicU32::new(1), chunks: Mutex::new(Vec::new()), cancel, progress };
        pool.scope(|s| walk(s, &b, root.to_path_buf(), 0));
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let n = b.next.load(Ordering::Relaxed) as usize;
        let mut ix = Index {
            root: root.to_path_buf(),
            parent: vec![NONE; n],
            name: vec![0; n],
            flags: vec![0; n],
            names: Names::default(),
            dirs: HashMap::default(),
            dirty: true,
        };
        ix.names.push(&root.to_string_lossy());
        ix.flags[0] = DIR;
        let mut intern: HashMap<&str, u32, FxBuild> = HashMap::default();
        let chunks = b.chunks.into_inner().unwrap();
        for c in &chunks {
            let mut start = 0usize;
            for (k, &end) in c.ends.iter().enumerate() {
                let s = &c.text[start..end as usize];
                start = end as usize;
                let nid = match intern.get(s) {
                    Some(&id) => id,
                    None => {
                        let id = ix.names.push(s);
                        intern.insert(s, id);
                        id
                    }
                };
                let id = (c.base + k as u32) as usize;
                ix.parent[id] = c.parent;
                ix.name[id] = nid;
                ix.flags[id] = c.flags[k];
            }
        }
        drop(intern);
        drop(chunks);
        // Los vectores crecen al doble: sin esto, la tabla de nombres podría ocupar casi el doble
        // de lo que tiene.
        ix.names.text.shrink_to_fit();
        ix.names.ends.shrink_to_fit();
        ix.rebuild_dirs();
        Some(ix)
    }

    /// El índice a partir de la MFT ([`crate::win::usn::read_mft`]): lo mismo que [`Index::build`]
    /// pero sin listar carpeta a carpeta. Se descarta lo que no cuelga de la raíz (archivos del
    /// sistema de NTFS) y, como al recorrer, lo que hay dentro de enlaces y carpetas omitidas.
    pub fn from_mft(root: &Path, root_frn: u64, recs: Vec<crate::win::usn::MftRec>) -> Index {
        let at: HashMap<u64, u32, FxBuild> = recs.iter().enumerate().map(|(i, r)| (r.frn, i as u32)).collect();
        // 0 sin decidir, 1 dentro, 2 fuera.
        let mut state = vec![0u8; recs.len()];
        let mut chain: Vec<u32> = Vec::new();
        for i in 0..recs.len() {
            if state[i] != 0 {
                continue;
            }
            chain.clear();
            let mut cur = i as u32;
            // Se sube hasta la raíz o algo ya decidido; luego se decide toda la cadena de arriba abajo.
            let verdict = loop {
                if state[cur as usize] != 0 {
                    break state[cur as usize];
                }
                chain.push(cur);
                if chain.len() > 4096 {
                    break 2;
                }
                let r = &recs[cur as usize];
                if r.parent == root_frn {
                    break 1;
                }
                match at.get(&r.parent) {
                    Some(&p) => {
                        let pr = &recs[p as usize];
                        if !enters(flags_of(pr.attrs), &pr.name) {
                            break 2;
                        }
                        cur = p;
                    }
                    None => break 2,
                }
            };
            // `verdict` es lo del primero ya decidido (o la raíz); los de la cadena heredan, pero
            // cada uno solo entra si su padre deja entrar (comprobado al subir).
            for &c in chain.iter().rev() {
                state[c as usize] = verdict;
            }
        }
        let mut id_of = vec![NONE; recs.len()];
        let mut n = 1u32;
        for i in 0..recs.len() {
            if state[i] == 1 {
                id_of[i] = n;
                n += 1;
            }
        }
        let mut ix = Index {
            root: root.to_path_buf(),
            parent: vec![NONE; n as usize],
            name: vec![0; n as usize],
            flags: vec![0; n as usize],
            names: Names::default(),
            dirs: HashMap::default(),
            dirty: true,
        };
        ix.names.push(&root.to_string_lossy());
        ix.flags[0] = DIR;
        let mut intern: HashMap<&str, u32, FxBuild> = HashMap::default();
        for (i, r) in recs.iter().enumerate() {
            let id = id_of[i];
            if id == NONE {
                continue;
            }
            let nid = match intern.get(r.name.as_str()) {
                Some(&x) => x,
                None => {
                    let x = ix.names.push(&r.name);
                    intern.insert(&r.name, x);
                    x
                }
            };
            let id = id as usize;
            ix.parent[id] = if r.parent == root_frn { 0 } else { id_of[at[&r.parent] as usize] };
            ix.name[id] = nid;
            ix.flags[id] = flags_of(r.attrs);
        }
        drop(intern);
        ix.names.text.shrink_to_fit();
        ix.names.ends.shrink_to_fit();
        ix.rebuild_dirs();
        ix
    }

    fn rebuild_dirs(&mut self) {
        let n = self.flags.iter().filter(|&&f| f & DIR != 0 && f & REMOVED == 0).count();
        let mut m: HashMap<(u32, u64), u32, FxBuild> = HashMap::with_capacity_and_hasher(n, FxBuild::default());
        for i in 1..self.parent.len() {
            if self.flags[i] & DIR != 0 && self.flags[i] & REMOVED == 0 {
                m.insert((self.parent[i], key_hash(self.names.get(self.name[i]))), i as u32);
            }
        }
        self.dirs = m;
    }

    pub fn name_of(&self, i: u32) -> &str {
        self.names.get(self.name[i as usize])
    }

    pub fn path(&self, i: u32) -> PathBuf {
        let mut parts = Vec::new();
        let mut cur = i;
        while cur != 0 && cur != NONE {
            parts.push(self.name_of(cur));
            cur = self.parent[cur as usize];
        }
        let mut p = self.root.clone();
        for s in parts.iter().rev() {
            p.push(s);
        }
        p
    }

    /// Id de la carpeta `path` (debe estar bajo la raíz).
    pub fn find_dir(&self, path: &Path) -> Option<u32> {
        let rest = strip_root(path, &self.root)?;
        let mut cur = 0u32;
        for comp in rest.components() {
            let s = comp.as_os_str().to_string_lossy();
            let id = *self.dirs.get(&(cur, key_hash(&s)))?;
            if self.flags[id as usize] & REMOVED != 0 || !same_name(self.name_of(id), &s) {
                return None;
            }
            cur = id;
        }
        Some(cur)
    }

    /// Sigue vivo y visible (con `under`, además dentro de esa carpeta). Lo oculto solo cuenta
    /// por debajo de `under`: buscando dentro de AppData (oculta) se encuentra lo que hay en ella.
    #[inline]
    fn visible(&self, i: u32, under: u32, hidden: bool) -> bool {
        let mut cur = i;
        // Se sube hasta la raíz; `reached` = ya se pasó por `under`.
        let mut reached = false;
        loop {
            let f = self.flags[cur as usize];
            if f & REMOVED != 0 {
                return false;
            }
            if cur == under {
                reached = true;
            }
            if !reached && !hidden && f & HIDDEN != 0 {
                return false;
            }
            let p = self.parent[cur as usize];
            if p == NONE || cur == 0 {
                return reached;
            }
            cur = p;
        }
    }

    /// Busca `m` dentro de la carpeta `under` (la raíz si `None`), los `max` más relevantes.
    pub fn search(&self, m: &Matcher, under: Option<&Path>, hidden: bool, max: usize) -> Option<Vec<Hit>> {
        let scope = match under {
            Some(u) => self.find_dir(u)?,
            None => 0,
        };
        let hit: Vec<bool> = (0..self.names.len() as u32)
            .into_par_iter()
            .map(|i| i != 0 && m.matches(self.names.get(i)))
            .collect();
        let mut ids: Vec<(u8, u16, u32)> = (1..self.parent.len() as u32)
            .into_par_iter()
            .filter(|&i| {
                hit[self.name[i as usize] as usize]
                    && m.wants_dir().is_none_or(|d| (self.flags[i as usize] & DIR != 0) == d)
                    && i != scope
                    && self.visible(i, scope, hidden)
            })
            .map(|i| {
                let n = self.name_of(i);
                (m.rank(n), n.len().min(u16::MAX as usize) as u16, i)
            })
            .collect();
        if ids.len() > max {
            ids.select_nth_unstable(max);
            ids.truncate(max);
        }
        ids.par_sort_unstable();
        Some(
            ids.into_iter()
                .map(|(_, _, i)| Hit { path: self.path(i) })
                .collect(),
        )
    }

    fn push(&mut self, parent: u32, name: &str, f: u8) -> u32 {
        let id = self.parent.len() as u32;
        let nid = self.names.push(name);
        grow(&mut self.parent, 1);
        grow(&mut self.name, 1);
        grow(&mut self.flags, 1);
        self.parent.push(parent);
        self.name.push(nid);
        self.flags.push(f);
        if f & DIR != 0 {
            self.dirs.insert((parent, key_hash(name)), id);
        }
        id
    }

    /// Añade el contenido de una carpeta nueva (recorrido secuencial: suelen ser pocas).
    fn add_tree(&mut self, dir: &Path, id: u32, cancel: &AtomicBool) {
        let mut stack = vec![(dir.to_path_buf(), id)];
        while let Some((d, pid)) = stack.pop() {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let mut items = Vec::new();
            let _ = for_each_raw(&d, |e| {
                let len = e.cFileName.iter().position(|&x| x == 0).unwrap_or(260);
                items.push((String::from_utf16_lossy(&e.cFileName[..len]), flags_of(e.dwFileAttributes)));
                true
            });
            for (name, f) in items {
                let cid = self.push(pid, &name, f);
                if enters(f, &name) {
                    stack.push((d.join(&name), cid));
                }
            }
        }
    }

    /// Vuelve a listar las carpetas `dirs` (y las crea si son nuevas) y aplica las diferencias.
    pub fn refresh_dirs(&mut self, dirs: &[PathBuf], cancel: &AtomicBool) {
        let targets = self.refresh_targets(dirs);
        let lists = list_targets(targets, cancel);
        for (id, path) in self.apply_listings(lists) {
            self.add_tree(&path, id, cancel);
        }
    }

    /// Las carpetas indexadas que hay que volver a listar para estos cambios: cada ruta se
    /// resuelve a la carpeta indexada más cercana que la contiene. (Solo memoria: rápido.)
    pub fn refresh_targets(&self, dirs: &[PathBuf]) -> Vec<(u32, PathBuf)> {
        let mut targets: HashSet<u32, FxBuild> = HashSet::default();
        for d in dirs {
            let mut p = d.clone();
            loop {
                if let Some(id) = self.find_dir(&p) {
                    targets.insert(id);
                    break;
                }
                if !p.pop() || strip_root(&p, &self.root).is_none() {
                    break;
                }
            }
        }
        targets.into_iter().map(|t| (t, self.path(t))).collect()
    }

    /// Aplica lo listado por [`list_targets`]. Devuelve las carpetas nuevas (id, ruta), cuyo
    /// contenido aún no está: hay que listarlas también. (Solo memoria: rápido.)
    pub fn apply_listings(&mut self, lists: Vec<Listed>) -> Vec<(u32, PathBuf)> {
        let mut new_dirs = Vec::new();
        if lists.is_empty() {
            return new_dirs;
        }
        let mut kids: HashMap<u32, Vec<u32>, FxBuild> = lists.iter().map(|l| (l.id, Vec::new())).collect();
        for i in 1..self.parent.len() {
            if self.flags[i] & REMOVED == 0
                && let Some(v) = kids.get_mut(&self.parent[i])
            {
                v.push(i as u32);
            }
        }
        for l in lists {
            let t = l.id;
            let Some(mut fresh) = l.entries else {
                if t != 0 && !l.exists {
                    self.flags[t as usize] |= REMOVED;
                    self.dirty = true;
                }
                continue;
            };
            for k in kids.remove(&t).unwrap_or_default() {
                let key = self.name_of(k).to_lowercase();
                match fresh.remove(&key) {
                    Some((real, f)) if real == self.name_of(k) => {
                        let old = self.flags[k as usize];
                        self.flags[k as usize] = f;
                        if old & DIR == 0 && f & DIR != 0 {
                            self.dirs.insert((t, key_hash(&real)), k);
                        }
                    }
                    other => {
                        // Desaparecido (o renombrado solo en mayúsculas: se añade otra vez abajo).
                        self.flags[k as usize] |= REMOVED;
                        if let Some(o) = other {
                            fresh.insert(key, o);
                        }
                    }
                }
            }
            for (_, (name, f)) in fresh {
                let id = self.push(t, &name, f);
                if enters(f, &name) {
                    new_dirs.push((id, l.path.join(&name)));
                }
            }
            self.dirty = true;
        }
        new_dirs
    }

    // --- Guardado: el índice se reutiliza al abrir sin recorrer el disco otra vez. ---

    const MAGIC: &'static [u8; 8] = b"EXPIDX01";

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        let tmp = file.with_extension("tmp");
        {
            let mut w = BufWriter::with_capacity(1 << 20, std::fs::File::create(&tmp)?);
            w.write_all(Self::MAGIC)?;
            let root = self.root.to_string_lossy();
            w.write_all(&(root.len() as u32).to_le_bytes())?;
            w.write_all(root.as_bytes())?;
            w.write_all(&(self.parent.len() as u32).to_le_bytes())?;
            for &p in &self.parent {
                w.write_all(&p.to_le_bytes())?;
            }
            for &n in &self.name {
                w.write_all(&n.to_le_bytes())?;
            }
            w.write_all(&self.flags)?;
            w.write_all(&(self.names.ends.len() as u32).to_le_bytes())?;
            for &e in &self.names.ends {
                w.write_all(&e.to_le_bytes())?;
            }
            w.write_all(&self.names.text)?;
            w.flush()?;
        }
        std::fs::rename(tmp, file)
    }

    pub fn load(file: &Path, root: &Path) -> Option<Index> {
        let f = std::fs::File::open(file).ok()?;
        let file_len = f.metadata().ok()?.len() as usize;
        let mut r = BufReader::with_capacity(1 << 20, f);
        let mut magic = [0u8; 8];
        r.read_exact(&mut magic).ok()?;
        if &magic != Self::MAGIC {
            return None;
        }
        let rl = read_u32(&mut r)? as usize;
        let mut rb = vec![0u8; rl];
        r.read_exact(&mut rb).ok()?;
        if !same_name(&String::from_utf8(rb).ok()?, &root.to_string_lossy()) {
            return None;
        }
        let n = read_u32(&mut r)? as usize;
        let parent = read_u32s(&mut r, n)?;
        let name = read_u32s(&mut r, n)?;
        let mut flags = vec![0u8; n];
        r.read_exact(&mut flags).ok()?;
        let nn = read_u32(&mut r)? as usize;
        let ends = read_u32s(&mut r, nn)?;
        // Del tamaño justo (read_to_end iría doblando la reserva).
        let used = 8 + 4 + rl + 4 + n * 9 + 4 + nn * 4;
        let mut text = Vec::with_capacity(file_len.saturating_sub(used));
        r.read_to_end(&mut text).ok()?;
        if ends.last().copied().unwrap_or(0) as usize != text.len()
            || std::str::from_utf8(&text).is_err()
            || name.iter().any(|&x| x as usize >= nn)
            || parent.iter().enumerate().any(|(i, &p)| i > 0 && p as usize >= n)
        {
            return None;
        }
        let mut ix = Index {
            root: root.to_path_buf(),
            parent,
            name,
            flags,
            names: Names { text, ends },
            dirs: HashMap::default(),
            dirty: false,
        };
        ix.rebuild_dirs();
        Some(ix)
    }
}

fn read_u32(r: &mut impl Read) -> Option<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b).ok()?;
    Some(u32::from_le_bytes(b))
}

fn read_u32s(r: &mut impl Read, n: usize) -> Option<Vec<u32>> {
    let mut bytes = vec![0u8; n.checked_mul(4)?];
    r.read_exact(&mut bytes).ok()?;
    Some(bytes.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}

/// La parte de `path` bajo `root`, sin distinguir mayúsculas (`None` si no está debajo).
pub fn strip_root<'a>(path: &'a Path, root: &Path) -> Option<&'a Path> {
    let ps = path.to_str()?;
    let rs = root.to_str()?;
    let rs_trim = rs.trim_end_matches('\\');
    if ps.len() < rs_trim.len() || !ps[..rs_trim.len()].eq_ignore_ascii_case(rs_trim) {
        return None;
    }
    let rest = &ps[rs_trim.len()..];
    if !rest.is_empty() && !rest.starts_with('\\') {
        return None;
    }
    Some(Path::new(rest.trim_start_matches('\\')))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> (PathBuf, Index) {
        let base = std::env::temp_dir().join(format!("explorador-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("Fotos/Viaje 2024")).unwrap();
        std::fs::create_dir_all(base.join("Documentos")).unwrap();
        std::fs::write(base.join("Fotos/Viaje 2024/playa.jpg"), b"x").unwrap();
        std::fs::write(base.join("Fotos/montaña.jpg"), b"x").unwrap();
        std::fs::write(base.join("Documentos/Factura.pdf"), b"x").unwrap();
        let ix = Index::build(&base, &AtomicBool::new(false), &AtomicUsize::new(0)).unwrap();
        (base, ix)
    }

    #[test]
    fn from_mft_records() {
        use crate::win::usn::MftRec;
        let r = |frn: u64, parent: u64, name: &str, attrs: u32| MftRec { frn, parent, name: name.into(), attrs };
        let d = ATTR_DIRECTORY;
        // Desordenados como vienen de la MFT: hijos antes que padres.
        let recs = vec![
            r(20, 10, "playa.jpg", 0),
            r(10, 5, "Fotos", d),
            r(30, 5, "$Recycle.Bin", d | ATTR_HIDDEN),
            r(31, 30, "borrado.jpg", 0),
            r(40, 5, "Enlace", d | ATTR_REPARSE),
            r(41, 40, "otro.jpg", 0),
            r(50, 99, "huerfano.jpg", 0),
            r(60, 61, "ciclo.jpg", 0),
            r(61, 60, "ciclo2", d),
            r(70, 10, "Viaje", d),
            r(71, 70, "mar.jpg", 0),
        ];
        let root = Path::new(r"X:\");
        let ix = Index::from_mft(root, 5, recs);
        let m = Matcher::new("*.jpg").unwrap();
        let mut hits: Vec<String> = ix.search(&m, None, true, 100).unwrap().into_iter().map(|h| h.path.to_string_lossy().into_owned()).collect();
        hits.sort();
        assert_eq!(hits, vec![r"X:\Fotos\Viaje\mar.jpg".to_string(), r"X:\Fotos\playa.jpg".to_string()]);
        // Las carpetas omitidas y los enlaces aparecen, pero no lo de dentro.
        assert!(ix.find_dir(&root.join("Fotos").join("Viaje")).is_some());
        assert_eq!(ix.len(), 1 + 6);
    }

    #[test]
    fn build_search_refresh_save() {
        let (base, mut ix) = tree();
        let m = Matcher::new("*.jpg").unwrap();
        let hits = ix.search(&m, None, false, 100).unwrap();
        assert_eq!(hits.len(), 2);
        assert!(hits.iter().any(|h| h.path == base.join("Fotos/Viaje 2024/playa.jpg")));

        let docs = base.join("Documentos");
        let in_docs = ix.search(&m, Some(&docs), false, 100).unwrap();
        assert!(in_docs.is_empty());

        // Cambios: se borra una carpeta entera y aparece un archivo nuevo.
        std::fs::remove_dir_all(base.join("Fotos/Viaje 2024")).unwrap();
        std::fs::write(docs.join("escaneo.jpg"), b"x").unwrap();
        ix.refresh_dirs(&[base.join("Fotos"), docs.clone()], &AtomicBool::new(false));
        let hits = ix.search(&m, None, false, 100).unwrap();
        let names: Vec<_> = hits.iter().map(|h| h.path.file_name().unwrap().to_string_lossy().to_string()).collect();
        assert_eq!(hits.len(), 2, "{names:?}");
        assert!(names.contains(&"escaneo.jpg".to_string()));
        assert!(names.contains(&"montaña.jpg".to_string()));

        // Lo que hay dentro de una carpeta oculta se encuentra al buscar dentro de ella.
        let secret = base.join("Oculta");
        std::fs::create_dir_all(&secret).unwrap();
        std::fs::write(secret.join("dentro.jpg"), b"x").unwrap();
        std::process::Command::new("attrib").arg("+h").arg(&secret).status().unwrap();
        ix.refresh_dirs(&[base.clone()], &AtomicBool::new(false));
        assert_eq!(ix.search(&m, None, false, 100).unwrap().len(), 2);
        assert_eq!(ix.search(&m, Some(&secret), false, 100).unwrap().len(), 1);
        assert_eq!(ix.search(&m, None, true, 100).unwrap().len(), 3);
        std::process::Command::new("attrib").arg("-h").arg(&secret).status().unwrap();
        std::fs::remove_dir_all(&secret).unwrap();
        ix.refresh_dirs(&[base.clone()], &AtomicBool::new(false));

        let file = base.join("idx.bin");
        ix.save(&file).unwrap();
        let back = Index::load(&file, &base).unwrap();
        assert_eq!(back.search(&m, None, false, 100).unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn strip() {
        assert_eq!(strip_root(Path::new(r"C:\Users\x"), Path::new(r"c:\")), Some(Path::new(r"Users\x")));
        assert_eq!(strip_root(Path::new(r"C:\"), Path::new(r"C:\")), Some(Path::new("")));
        assert_eq!(strip_root(Path::new(r"D:\a"), Path::new(r"C:\")), None);
        assert_eq!(strip_root(Path::new(r"C:\ab"), Path::new(r"C:\a")), None);
    }
}

#[cfg(test)]
mod manual {
    use super::*;

    /// `cargo test -- --ignored indice_guardado --nocapture`
    #[test]
    #[ignore]
    fn indice_guardado() {
        let dir = crate::settings::index_dir();
        let t = std::time::Instant::now();
        let ix = Index::load(&dir.join("C__.idx"), Path::new("C:\\")).expect("no carga");
        println!("cargado en {:?}: {} entradas", t.elapsed(), ix.len());
        let m = Matcher::new("desc").unwrap();
        let t = std::time::Instant::now();
        let h = ix.search(&m, None, false, 30).unwrap_or_default();
        println!("{} resultados en {:?}: {:?}", h.len(), t.elapsed(), h.iter().take(5).map(|h| &h.path).collect::<Vec<_>>());
    }
}
