//! Búsqueda recorriendo el disco, para donde no hay índice (unidades de red, extraíbles, o
//! mientras el índice se construye). En paralelo, en segundo plano, y entrega los resultados por
//! lotes según aparecen: los primeros se ven al instante.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crossbeam_channel::Sender;

use crate::core::entry::{ATTR_DIRECTORY, ATTR_HIDDEN, ATTR_REPARSE, Entry};
use crate::core::query::Matcher;
use crate::win::listing::{entry_from, for_each_raw};

pub struct Found {
    pub parent: Arc<Path>,
    pub entry: Entry,
}

struct Ctx<'a> {
    m: &'a Matcher,
    hidden: bool,
    max: usize,
    found: AtomicUsize,
    cancel: &'a AtomicBool,
    tx: Sender<Vec<Found>>,
}

/// Recorre `root` mandando lotes por `tx`. Devuelve cuántos encontró.
pub fn search(root: &Path, m: &Matcher, hidden: bool, max: usize, cancel: &AtomicBool, tx: Sender<Vec<Found>>) -> usize {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, 16);
    let Ok(pool) = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|i| format!("buscar-{i}"))
        .build()
    else {
        return 0;
    };
    let c = Ctx { m, hidden, max, found: AtomicUsize::new(0), cancel, tx };
    pool.scope(|s| walk(s, &c, root.to_path_buf()));
    c.found.load(Ordering::Relaxed).min(max)
}

fn walk<'s>(s: &rayon::Scope<'s>, c: &'s Ctx<'s>, dir: PathBuf) {
    if c.cancel.load(Ordering::Relaxed) || c.found.load(Ordering::Relaxed) >= c.max {
        return;
    }
    let parent: Arc<Path> = Arc::from(dir.as_path());
    let mut hits = Vec::new();
    let _ = for_each_raw(&dir, |d| {
        let attrs = d.dwFileAttributes;
        if !c.hidden && attrs & ATTR_HIDDEN != 0 {
            return true;
        }
        let e = entry_from(d);
        if attrs & ATTR_DIRECTORY != 0 && attrs & ATTR_REPARSE == 0 {
            let child = dir.join(&*e.name);
            s.spawn(move |s| walk(s, c, child));
        }
        if c.m.matches_kind(&e.name, attrs & ATTR_DIRECTORY != 0) {
            hits.push(Found { parent: parent.clone(), entry: e });
        }
        true
    });
    if !hits.is_empty() {
        let before = c.found.fetch_add(hits.len(), Ordering::Relaxed);
        if before < c.max {
            hits.truncate(c.max - before);
            let _ = c.tx.send(hits);
        }
    }
}
