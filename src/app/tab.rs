//! Una pestaña: la carpeta (o los resultados de búsqueda) que se ve, su historial, orden,
//! filtro y selección. Los listados y búsquedas corren en hilos; aquí solo llegan sus lotes.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering as AtOrd};
use std::time::{Duration, Instant};

use rayon::prelude::*;

use crate::core::entry::Entry;
use crate::core::natsort::natural_cmp;
use crate::core::query::Query;
use crate::settings::ViewMode;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum SortCol {
    Name,
    Folder,
    Modified,
    Type,
    Size,
    /// El orden en que llegaron (resultados de búsqueda: los más relevantes primero).
    Relevance,
}

pub struct Item {
    pub entry: Entry,
    /// Carpeta del elemento en resultados de búsqueda (`None` = la carpeta de la pestaña).
    pub parent: Option<Arc<Path>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    Folder,
    Search { query: String, indexed: bool, everywhere: bool },
    /// Los archivos con una etiqueta de color.
    Tag(u8),
    /// «Este equipo»: las unidades y las carpetas del usuario.
    Computer,
    /// La Papelera de todas las unidades.
    Trash,
}

pub struct Tab {
    pub id: u64,
    pub path: PathBuf,
    pub back: Vec<PathBuf>,
    pub fwd: Vec<PathBuf>,
    pub items: Vec<Item>,
    /// Índices de `items` ordenados.
    pub order: Vec<u32>,
    /// `order` tras aplicar el filtro: lo que se ve.
    pub view: Vec<u32>,
    pub selected: HashSet<u32>,
    pub anchor: Option<u32>,
    /// Elemento con el foco del teclado.
    pub cursor: Option<u32>,
    pub scroll_to: Option<usize>,
    pub loading: bool,
    pub error: Option<String>,
    pub took: Option<Duration>,
    pub started: Instant,
    pub generation: u64,
    pub cancel: Arc<AtomicBool>,
    pub filter: String,
    pub mode: Mode,
    pub sort: (SortCol, bool),
    pub folder_sort: (SortCol, bool),
    /// Nombres a volver a seleccionar cuando acabe el listado (tras renombrar, crear, recargar).
    pub reselect: Vec<String>,
    /// Recargar cuando pase este instante (cambios en disco, agrupados).
    pub reload_at: Option<Instant>,
    pub watcher: Option<notify::RecommendedWatcher>,
    pub view_mode: ViewMode,
    /// Fijada a la izquierda: estrecha, solo con el icono, y no se cierra sin querer.
    pub pinned: bool,
    /// Nombre propio puesto por el usuario (en vez del de la carpeta).
    pub label: Option<String>,
    /// Desplazamiento y alto visible de la lista en el último fotograma (para seguir al cursor).
    pub scroll_off: f32,
    pub view_h: f32,
    pub resort_at: Option<Instant>,
    /// Aviso de la última búsqueda (filtros no entendidos, demasiados candidatos).
    pub search_note: Option<String>,
    /// La carpeta está dentro de un archivo comprimido (solo lectura).
    pub in_archive: bool,
    /// En la Papelera: lo borrado, en el mismo orden que `items`.
    pub trash: Vec<crate::win::trash::Trashed>,
    /// Elementos ya borrados que aún están en `items` (se ocultan hasta volver a listar).
    pub gone: HashSet<u32>,
}

impl Tab {
    pub fn new(id: u64, path: PathBuf, sort: (SortCol, bool), view_mode: ViewMode) -> Tab {
        let mode = super::places::mode_for(&path);
        Tab {
            id,
            path,
            back: Vec::new(),
            fwd: Vec::new(),
            items: Vec::new(),
            order: Vec::new(),
            view: Vec::new(),
            selected: HashSet::new(),
            anchor: None,
            cursor: None,
            scroll_to: None,
            loading: false,
            error: None,
            took: None,
            started: Instant::now(),
            generation: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            filter: String::new(),
            mode,
            sort,
            folder_sort: sort,
            reselect: Vec::new(),
            reload_at: None,
            watcher: None,
            view_mode,
            pinned: false,
            label: None,
            scroll_off: 0.0,
            view_h: 0.0,
            resort_at: None,
            search_note: None,
            in_archive: false,
            trash: Vec::new(),
            gone: HashSet::new(),
        }
    }

    pub fn title(&self) -> String {
        if let Mode::Search { query, .. } = &self.mode {
            return format!("Buscar: {query}");
        }
        if let Mode::Tag(_) = &self.mode {
            return "Etiqueta".into();
        }
        if let Some(t) = super::places::title(&self.mode) {
            return t.into();
        }
        self.path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.path.to_string_lossy().into_owned())
    }

    pub fn item_path(&self, i: u32) -> PathBuf {
        // En la Papelera, el archivo de verdad es el que está dentro de `$Recycle.Bin` (así copiar,
        // arrastrar o la vista previa usan lo borrado y no lo que haya ahora donde estaba).
        if let Some(x) = self.trash.get(i as usize).filter(|_| self.mode == Mode::Trash) {
            return x.data.clone();
        }
        let it = &self.items[i as usize];
        match &it.parent {
            Some(p) => p.join(&*it.entry.name),
            None => self.path.join(&*it.entry.name),
        }
    }

    /// Resultados (de una búsqueda, una etiqueta, la Papelera) o «Este equipo» en vez del contenido
    /// de una carpeta: no se puede pegar ni crear nada aquí.
    pub fn is_search(&self) -> bool {
        !matches!(self.mode, Mode::Folder)
    }

    pub fn tag(&self) -> Option<u8> {
        match self.mode {
            Mode::Tag(t) => Some(t),
            _ => None,
        }
    }

    /// Empieza un trabajo nuevo (listado o búsqueda): cancela el anterior y vacía la vista.
    pub fn begin(&mut self) -> (u64, Arc<AtomicBool>) {
        self.cancel.store(true, AtOrd::Relaxed);
        self.cancel = Arc::new(AtomicBool::new(false));
        self.generation += 1;
        self.items.clear();
        self.gone.clear();
        self.order.clear();
        self.view.clear();
        self.selected.clear();
        self.anchor = None;
        self.cursor = None;
        self.loading = true;
        self.error = None;
        self.took = None;
        self.started = Instant::now();
        self.reload_at = None;
        self.resort_at = None;
        (self.generation, self.cancel.clone())
    }

    pub fn add_batch(&mut self, batch: Vec<Item>) {
        let first = self.items.is_empty();
        self.items.extend(batch);
        if first {
            self.resort();
        } else if self.resort_at.is_none() {
            // Volver a ordenar 100.000 elementos con cada lote sería caro: como mucho cada 120 ms.
            self.resort_at = Some(Instant::now() + Duration::from_millis(120));
        }
    }

    pub fn finish(&mut self, result: Result<usize, String>) {
        self.loading = false;
        self.took = Some(self.started.elapsed());
        if let Err(e) = result {
            self.error = Some(e);
        }
        self.resort();
        if !self.reselect.is_empty() {
            let names: HashSet<String> = std::mem::take(&mut self.reselect).into_iter().map(|n| n.to_lowercase()).collect();
            for (row, &i) in self.view.iter().enumerate() {
                if names.contains(&self.items[i as usize].entry.name.to_lowercase()) {
                    self.selected.insert(i);
                    if self.cursor.is_none() {
                        self.cursor = Some(i);
                        self.anchor = Some(i);
                        self.scroll_to = Some(row);
                    }
                }
            }
        }
    }

    pub fn tick(&mut self) {
        if self.resort_at.is_some_and(|t| Instant::now() >= t) {
            self.resort();
        }
    }

    pub fn resort(&mut self) {
        self.resort_at = None;
        let mut order: Vec<u32> = (0..self.items.len() as u32).collect();
        let (col, asc) = self.sort;
        if col != SortCol::Relevance {
            let items = &self.items;
            let cmp = |a: &u32, b: &u32| cmp_items(&items[*a as usize], &items[*b as usize], col, asc);
            if order.len() > 20_000 {
                order.par_sort_by(cmp);
            } else {
                order.sort_by(cmp);
            }
        }
        self.order = order;
        self.apply_filter();
    }

    pub fn apply_filter(&mut self) {
        let in_folder = !self.is_search();
        match Query::parse(&self.filter).filter(|_| in_folder) {
            Some(q) => {
                // Nombre, tipo, tamaño, fecha y ruta; el contenido necesita buscar de verdad.
                let (items, dir) = (&self.items, &self.path);
                self.view = self
                    .order
                    .iter()
                    .copied()
                    .filter(|&i| {
                        let e = &items[i as usize].entry;
                        q.name.matches_kind(&e.name, e.is_dir()) && q.matches_meta(e) && (q.path.is_empty() || q.matches_path(&dir.join(&*e.name)))
                    })
                    .collect();
            }
            None => self.view = self.order.clone(),
        }
        if !self.gone.is_empty() {
            let gone = &self.gone;
            self.view.retain(|i| !gone.contains(i));
        }
        let visible: HashSet<u32> = self.view.iter().copied().collect();
        self.selected.retain(|i| visible.contains(i));
        if self.cursor.is_some_and(|c| !visible.contains(&c)) {
            self.cursor = None;
        }
    }

    pub fn set_sort(&mut self, col: SortCol) {
        if self.sort.0 == col {
            self.sort.1 = !self.sort.1;
        } else {
            // Fechas y tamaños empiezan por lo más reciente / más grande, como el Explorador.
            self.sort = (col, !matches!(col, SortCol::Modified | SortCol::Size));
        }
        if !self.is_search() {
            self.folder_sort = self.sort;
        }
        self.resort();
    }

    pub fn row_of(&self, item: u32) -> Option<usize> {
        self.view.iter().position(|&i| i == item)
    }

    pub fn selected_paths(&self) -> Vec<PathBuf> {
        let mut v: Vec<(usize, PathBuf)> = self
            .selected
            .iter()
            .map(|&i| (self.row_of(i).unwrap_or(usize::MAX), self.item_path(i)))
            .collect();
        v.sort_by_key(|(r, _)| *r);
        v.into_iter().map(|(_, p)| p).collect()
    }

    pub fn selected_size(&self) -> (u64, usize) {
        let mut size = 0;
        let mut dirs = 0;
        for &i in &self.selected {
            let e = &self.items[i as usize].entry;
            if e.is_dir() {
                dirs += 1;
            } else {
                size += e.size;
            }
        }
        (size, dirs)
    }

    /// Selección con clic: normal, Ctrl (alternar) o Mayús (rango desde el ancla).
    pub fn click(&mut self, item: u32, ctrl: bool, shift: bool) {
        if shift {
            let a = self.anchor.and_then(|a| self.row_of(a)).unwrap_or(0);
            let b = self.row_of(item).unwrap_or(0);
            if !ctrl {
                self.selected.clear();
            }
            let (lo, hi) = (a.min(b), a.max(b));
            self.selected.extend(self.view[lo..=hi].iter().copied());
        } else if ctrl {
            if !self.selected.remove(&item) {
                self.selected.insert(item);
            }
            self.anchor = Some(item);
        } else {
            self.selected.clear();
            self.selected.insert(item);
            self.anchor = Some(item);
        }
        self.cursor = Some(item);
    }

    /// Mueve el foco `delta` filas (con Mayús extiende la selección).
    pub fn move_cursor(&mut self, delta: isize, shift: bool, ctrl: bool) {
        if self.view.is_empty() {
            return;
        }
        let cur = self.cursor.and_then(|c| self.row_of(c));
        let row = match cur {
            None => {
                if delta < 0 {
                    self.view.len() - 1
                } else {
                    0
                }
            }
            Some(r) => (r as isize + delta).clamp(0, self.view.len() as isize - 1) as usize,
        };
        let item = self.view[row];
        if ctrl {
            self.cursor = Some(item);
        } else {
            self.click(item, false, shift);
        }
        self.scroll_to = Some(row);
    }

    pub fn select_all(&mut self) {
        self.selected = self.view.iter().copied().collect();
    }

    /// Salto por las primeras letras escritas ("tipo a tipo", como el Explorador).
    pub fn jump_to_prefix(&mut self, prefix: &str) {
        let p = crate::core::query::fold(prefix);
        let start = self.cursor.and_then(|c| self.row_of(c)).map_or(0, |r| if p.chars().count() == 1 { r + 1 } else { r });
        let n = self.view.len();
        for k in 0..n {
            let row = (start + k) % n;
            let i = self.view[row];
            if crate::core::query::fold(&self.items[i as usize].entry.name).starts_with(&p) {
                self.click(i, false, false);
                self.scroll_to = Some(row);
                return;
            }
        }
    }
}

fn ext_of(e: &Entry) -> &str {
    if e.is_dir() {
        return "";
    }
    match e.name.rfind('.') {
        Some(i) if i > 0 => &e.name[i + 1..],
        _ => "",
    }
}

fn cmp_items(a: &Item, b: &Item, col: SortCol, asc: bool) -> Ordering {
    // Carpetas siempre delante, como el Explorador.
    let d = b.entry.is_dir().cmp(&a.entry.is_dir());
    if d != Ordering::Equal {
        return d;
    }
    let o = match col {
        SortCol::Name | SortCol::Relevance => Ordering::Equal,
        SortCol::Modified => a.entry.modified.cmp(&b.entry.modified),
        SortCol::Size => a.entry.size.cmp(&b.entry.size),
        SortCol::Type => {
            let (x, y) = (ext_of(&a.entry), ext_of(&b.entry));
            x.bytes().map(|c| c.to_ascii_lowercase()).cmp(y.bytes().map(|c| c.to_ascii_lowercase()))
        }
        SortCol::Folder => match (&a.parent, &b.parent) {
            (Some(x), Some(y)) => natural_cmp(&x.to_string_lossy(), &y.to_string_lossy()),
            _ => Ordering::Equal,
        },
    }
    .then_with(|| natural_cmp(&a.entry.name, &b.entry.name));
    if asc { o } else { o.reverse() }
}
