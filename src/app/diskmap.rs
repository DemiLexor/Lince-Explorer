//! Mapa de uso del disco: analiza una carpeta (o una unidad entera) en paralelo y la dibuja como
//! rectángulos proporcionales al tamaño (treemap «squarified»), con carpetas anidadas y colores por
//! tipo de archivo. Clic en una carpeta para entrar; Esc o la ruta de arriba para salir.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{self, Align2, Color32, CornerRadius, Id, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use rayon::prelude::*;

use super::ui::{body, galley_trunc, semibold, Palette};
use super::{Action, ExplorerApp};
use crate::core::entry::{ATTR_REPARSE, ext_of};
use crate::core::format;

/// Categorías de color. La última es «el resto» (archivos pequeños agrupados, espacio sin leer).
const CATS: &[(&str, [u8; 3])] = &[
    ("Vídeos", [175, 82, 222]),
    ("Imágenes", [255, 149, 0]),
    ("Audio", [255, 45, 85]),
    ("Documentos", [0, 122, 255]),
    ("Código", [48, 176, 199]),
    ("Comprimidos", [162, 132, 94]),
    ("Programas", [88, 86, 214]),
    ("Otros", [142, 142, 147]),
];
const REST: u8 = 8;
const DIR: u8 = 9;

fn category(name: &str) -> u8 {
    static MAP: std::sync::OnceLock<std::collections::HashMap<&'static str, u8>> = std::sync::OnceLock::new();
    let map = MAP.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        // De menos a más prioritario: lo último pisa (un .ps1 es código antes que programa).
        let groups: [(&[&str], u8); 7] = [
            (&["programa"], 6),
            (&["comprimido"], 5),
            (&["codigo"], 4),
            (&["documento", "hoja", "presentacion", "texto"], 3),
            (&["audio"], 2),
            (&["imagen"], 1),
            (&["video"], 0),
        ];
        for (words, k) in groups {
            for w in words {
                for e in crate::core::query::kind_exts(w).unwrap_or(&[]) {
                    m.insert(*e, k);
                }
            }
        }
        for e in ["dll", "sys", "pak", "dat", "bin"] {
            m.entry(e).or_insert(6);
        }
        m
    });
    let ext = ext_of(name);
    map.get(ext.as_str()).copied().unwrap_or(7)
}

fn cat_color(k: u8, alpha: u8) -> Color32 {
    let [r, g, b] = CATS.get(k as usize).map_or([150, 150, 155], |c| c.1);
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

pub struct Node {
    pub name: Box<str>,
    pub size: u64,
    pub files: u64,
    /// Categoría (archivos), `DIR` o `REST`.
    pub kind: u8,
    /// Para carpetas: la categoría que más ocupa dentro (para colorearlas de lejos).
    pub main: u8,
    /// Ordenados de mayor a menor.
    pub children: Vec<Node>,
}

#[derive(Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub bytes: AtomicU64,
    pub dirs: AtomicU64,
}

/// Cuántos archivos sueltos se guardan por carpeta (los demás se agrupan en «N archivos más»).
const KEEP_FILES: usize = 40;

fn scan(dir: &Path, name: Box<str>, prog: &Progress, cancel: &AtomicBool, cats: &[AtomicU64; 9]) -> Node {
    let mut files: Vec<(Box<str>, u64, u8)> = Vec::new();
    let mut dirs: Vec<Box<str>> = Vec::new();
    let _ = crate::win::listing::for_each_raw(dir, |d| {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        let e = crate::win::listing::entry_from(d);
        if e.is_dir() {
            // Las uniones y enlaces apuntan a otro sitio: contarlos sería contar dos veces.
            if e.attrs & ATTR_REPARSE == 0 {
                dirs.push(e.name);
            }
        } else {
            let k = category(&e.name);
            files.push((e.name, e.size, k));
        }
        true
    });
    let bytes: u64 = files.iter().map(|f| f.1).sum();
    prog.files.fetch_add(files.len() as u64, Ordering::Relaxed);
    prog.bytes.fetch_add(bytes, Ordering::Relaxed);
    prog.dirs.fetch_add(1, Ordering::Relaxed);
    let mut by_cat = [0u64; 9];
    for f in &files {
        by_cat[f.2 as usize] += f.1;
        cats[f.2 as usize].fetch_add(f.1, Ordering::Relaxed);
    }
    let subs: Vec<Node> = dirs.par_iter().map(|n| scan(&dir.join(&**n), n.clone(), prog, cancel, cats)).collect();
    files.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    let nfiles = files.len() as u64;
    let mut children: Vec<Node> = Vec::with_capacity(subs.len() + KEEP_FILES.min(files.len()) + 1);
    let mut size = bytes;
    let mut total_files = nfiles;
    for s in subs {
        size += s.size;
        total_files += s.files;
        by_cat[s.main as usize] += s.size;
        children.push(s);
    }
    let rest: Vec<(Box<str>, u64, u8)> = if files.len() > KEEP_FILES { files.split_off(KEEP_FILES) } else { Vec::new() };
    for (name, size, kind) in files {
        children.push(Node { name, size, files: 1, kind, main: kind, children: Vec::new() });
    }
    if !rest.is_empty() {
        let s: u64 = rest.iter().map(|f| f.1).sum();
        children.push(Node { name: format!("{} archivos más", rest.len()).into(), size: s, files: rest.len() as u64, kind: REST, main: REST, children: Vec::new() });
    }
    children.retain(|c| c.size > 0 || c.kind == DIR);
    children.sort_unstable_by(|a, b| b.size.cmp(&a.size));
    let main = (0..8).max_by_key(|&k| by_cat[k]).unwrap_or(7) as u8;
    Node { name, size, files: total_files, kind: DIR, main, children }
}

pub struct DiskMap {
    pub tab: u64,
    pub root: PathBuf,
    pub progress: Arc<Progress>,
    pub cancel: Arc<AtomicBool>,
    pub result: Arc<Mutex<Option<Arc<Node>>>>,
    pub cats: Arc<[AtomicU64; 9]>,
    pub tree: Option<Arc<Node>>,
    /// Índices desde la raíz hasta la carpeta que se ve.
    pub focus: Vec<usize>,
    pub started: Instant,
    pub took: Option<Duration>,
    /// Bajo el ratón (índices desde la raíz) y el menú contextual abierto.
    hover: Option<Vec<usize>>,
    menu: Option<Vec<usize>>,
}

impl DiskMap {
    pub fn start(tab: u64, root: PathBuf, used: Option<u64>, ctx: egui::Context) -> DiskMap {
        let progress = Arc::new(Progress::default());
        let cancel = Arc::new(AtomicBool::new(false));
        let result = Arc::new(Mutex::new(None));
        let cats: Arc<[AtomicU64; 9]> = Arc::new(Default::default());
        let (p, c, r, k, dir) = (progress.clone(), cancel.clone(), result.clone(), cats.clone(), root.clone());
        std::thread::Builder::new()
            .name("mapa del disco".into())
            .spawn(move || {
                let name: Box<str> = dir.file_name().map_or_else(|| dir.to_string_lossy().into(), |n| n.to_string_lossy().into());
                let mut tree = scan(&dir, name, &p, &c, &k);
                // En una unidad entera: lo que ocupa y no se pudo leer (sistema, sin permiso).
                if let Some(used) = used
                    && used > tree.size + (64 << 20)
                {
                    let missing = used - tree.size;
                    tree.children.push(Node { name: "Sistema y sin acceso".into(), size: missing, files: 0, kind: REST, main: REST, children: Vec::new() });
                    tree.children.sort_unstable_by(|a, b| b.size.cmp(&a.size));
                    tree.size = used;
                }
                if !c.load(Ordering::Relaxed) {
                    *r.lock().unwrap() = Some(Arc::new(tree));
                }
                ctx.request_repaint();
            })
            .expect("hilo del mapa");
        DiskMap { tab, root, progress, cancel, result, cats, tree: None, focus: Vec::new(), started: Instant::now(), took: None, hover: None, menu: None }
    }

    fn node(&self, path: &[usize]) -> Option<&Node> {
        let mut n: &Node = self.tree.as_deref()?;
        for &i in path {
            n = n.children.get(i)?;
        }
        Some(n)
    }

    /// La ruta en disco de un nodo (`None` para «el resto»).
    fn disk_path(&self, path: &[usize]) -> Option<PathBuf> {
        let mut n: &Node = self.tree.as_deref()?;
        let mut p = self.root.clone();
        for &i in path {
            n = n.children.get(i)?;
            if n.kind == REST {
                return None;
            }
            p.push(&*n.name);
        }
        Some(p)
    }
}

impl Drop for DiskMap {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// Reparte `rect` en rectángulos de área proporcional a `values` (de mayor a menor), lo más
/// cuadrados posible (Bruls, Huizing y van Wijk).
pub fn squarify(values: &[f64], r: Rect) -> Vec<Rect> {
    let total: f64 = values.iter().sum();
    if total <= 0.0 || r.width() < 1.0 || r.height() < 1.0 {
        return vec![Rect::NOTHING; values.len()];
    }
    let scale = (r.width() as f64 * r.height() as f64) / total;
    let areas: Vec<f64> = values.iter().map(|v| v * scale).collect();
    let worst = |row: &[f64], side: f64| -> f64 {
        let s: f64 = row.iter().sum();
        let (mx, mn) = row.iter().fold((0f64, f64::MAX), |(a, b), &x| (a.max(x), b.min(x)));
        if mn <= 0.0 || s <= 0.0 {
            return f64::MAX;
        }
        let (s2, w2) = (s * s, side * side);
        (w2 * mx / s2).max(s2 / (w2 * mn))
    };
    let mut out = Vec::with_capacity(values.len());
    let mut rect = r;
    let mut i = 0;
    while i < areas.len() {
        let side = rect.width().min(rect.height()) as f64;
        let mut j = i + 1;
        let mut best = worst(&areas[i..j], side);
        while j < areas.len() {
            let w = worst(&areas[i..=j], side);
            if w > best {
                break;
            }
            best = w;
            j += 1;
        }
        let sum: f64 = areas[i..j].iter().sum();
        if rect.width() >= rect.height() {
            let w = (sum / rect.height() as f64) as f32;
            let mut y = rect.top();
            for a in &areas[i..j] {
                let h = if w > 0.0 { (*a / w as f64) as f32 } else { 0.0 };
                out.push(Rect::from_min_size(pos2(rect.left(), y), vec2(w, h)));
                y += h;
            }
            rect.min.x += w;
        } else {
            let h = (sum / rect.width() as f64) as f32;
            let mut x = rect.left();
            for a in &areas[i..j] {
                let w = if h > 0.0 { (*a / h as f64) as f32 } else { 0.0 };
                out.push(Rect::from_min_size(pos2(x, rect.top()), vec2(w, h)));
                x += w;
            }
            rect.min.y += h;
        }
        i = j;
    }
    out
}

struct Painting<'a> {
    painter: &'a egui::Painter,
    pal: &'a Palette,
    pointer: Option<Pos2>,
    hover: Option<(Vec<usize>, Rect)>,
    stack: Vec<usize>,
}

impl Painting<'_> {
    fn draw(&mut self, node: &Node, rect: Rect, depth: usize) {
        let vals: Vec<f64> = node.children.iter().map(|c| c.size as f64).collect();
        let rects = squarify(&vals, rect);
        for (i, (c, r)) in node.children.iter().zip(rects).enumerate() {
            if r.width() < 1.5 || r.height() < 1.5 {
                continue;
            }
            self.stack.push(i);
            let inside = self.pointer.is_some_and(|p| r.contains(p));
            if inside {
                self.hover = Some((self.stack.clone(), r));
            }
            self.cell(c, r, depth);
            self.stack.pop();
        }
    }

    fn cell(&mut self, n: &Node, r: Rect, depth: usize) {
        let p = self.painter;
        let dark = self.pal.dark;
        let gap = r.shrink(if r.width() > 6.0 && r.height() > 6.0 { 1.0 } else { 0.0 });
        if n.kind == DIR {
            let shade = if dark { 46 + 8 * depth.min(4) as u8 } else { 236 - 9 * depth.min(4) as u8 };
            let bg = Color32::from_gray(shade);
            let head = 17.0;
            if gap.width() > 46.0 && gap.height() > head + 14.0 && !n.children.is_empty() {
                p.rect_filled(gap, CornerRadius::same(4), bg);
                p.rect_stroke(gap, CornerRadius::same(4), Stroke::new(1.0, self.pal.sep), StrokeKind::Inside);
                let label = format!("{}  {}", n.name, format::size_human(n.size));
                let g = galley_trunc(p, &label, semibold(10.5), self.pal.text2, gap.width() - 10.0);
                p.galley(pos2(gap.left() + 5.0, gap.top() + (head - g.size().y) / 2.0), g, self.pal.text2);
                let inner = Rect::from_min_max(pos2(gap.left() + 2.0, gap.top() + head), gap.max - vec2(2.0, 2.0));
                if depth < 6 {
                    self.draw(n, inner, depth + 1);
                }
            } else {
                // Carpeta pequeña: un bloque del color de lo que más tiene dentro.
                p.rect_filled(gap, CornerRadius::same(2), cat_color(n.main, 150));
                self.label(n, gap, Color32::WHITE);
            }
        } else {
            let fill = if n.kind == REST { if dark { Color32::from_gray(80) } else { Color32::from_gray(196) } } else { cat_color(n.kind, 225) };
            p.rect_filled(gap, CornerRadius::same(2), fill);
            let fg = if n.kind == REST && !dark { self.pal.text2 } else { Color32::WHITE };
            self.label(n, gap, fg);
        }
    }

    fn label(&self, n: &Node, r: Rect, color: Color32) {
        if r.width() < 44.0 || r.height() < 16.0 {
            return;
        }
        let p = self.painter;
        let g = galley_trunc(p, &n.name, body(11.0), color, r.width() - 8.0);
        let h = g.size().y;
        p.galley(pos2(r.left() + 4.0, r.top() + 3.0), g, color);
        if r.height() > 34.0 {
            let g = galley_trunc(p, &format::size_human(n.size), body(10.0), color.gamma_multiply(0.85), r.width() - 8.0);
            p.galley(pos2(r.left() + 4.0, r.top() + 4.0 + h), g, color);
        }
    }
}

impl ExplorerApp {
    pub(super) fn open_disk_map(&mut self, root: PathBuf) {
        let used = self.drives.iter().find(|d| d.root == root).map(|d| d.total.saturating_sub(d.free));
        let tab = self.tab().id;
        self.dupes = None;
        self.diskmap = Some(DiskMap::start(tab, root, used, self.ctx.clone()));
    }

    /// Si la pestaña activa está mostrando el mapa del disco.
    pub(super) fn showing_disk_map(&self) -> bool {
        self.diskmap.as_ref().is_some_and(|d| d.tab == self.tab().id)
    }

    pub(super) fn disk_view(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let Some(dm) = self.diskmap.as_mut() else { return };
        if dm.tree.is_none()
            && let Some(t) = dm.result.lock().unwrap().take()
        {
            dm.tree = Some(t);
            dm.took = Some(dm.started.elapsed());
        }
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, pal.bg);

        // Cabecera: ruta (clic para salir a ese nivel), totales y cerrar.
        let head = Rect::from_min_size(full.min, vec2(full.width(), 34.0));
        let mut close = false;
        let mut go: Option<usize> = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(head.shrink2(vec2(10.0, 0.0))), |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new("\u{EDA2}").font(super::ui::glyph_font(14.0)).color(pal.accent));
                ui.label(RichText::new("Uso del disco").font(semibold(12.5)).color(pal.text));
                ui.add_space(6.0);
                let mut names: Vec<String> = vec![dm.root.file_name().map_or_else(|| dm.root.display().to_string(), |n| n.to_string_lossy().into_owned())];
                if let Some(mut n) = dm.tree.as_deref() {
                    for &i in &dm.focus {
                        n = &n.children[i];
                        names.push(n.name.to_string());
                    }
                }
                let last = names.len() - 1;
                for (k, name) in names.iter().enumerate() {
                    if k > 0 {
                        ui.label(RichText::new("›").color(pal.text3));
                    }
                    let txt = RichText::new(name).font(body(12.0)).color(if k == last { pal.text } else { pal.accent });
                    if ui.add(egui::Label::new(txt).sense(Sense::click())).clicked() && k < last {
                        go = Some(k);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new("Cerrar").corner_radius(5.0)).on_hover_text("Volver a la lista (Esc)").clicked() {
                        close = true;
                    }
                    let txt = match (dm.tree.as_deref(), dm.took) {
                        (Some(_), Some(t)) => {
                            let n = dm.node(&dm.focus).unwrap();
                            format!("{} · {} · analizado en {}", format::size_human(n.size), format::count(n.files, "archivo", "archivos"), format::duration(t))
                        }
                        _ => String::new(),
                    };
                    ui.label(RichText::new(txt).font(body(11.0)).color(pal.text2));
                });
            });
        });
        if let Some(k) = go {
            dm.focus.truncate(k);
        }
        ui.painter().hline(full.x_range(), head.bottom(), Stroke::new(1.0, pal.sep));

        let legend_h = 26.0;
        let area = Rect::from_min_max(pos2(full.left() + 8.0, head.bottom() + 8.0), pos2(full.right() - 8.0, full.bottom() - legend_h - 4.0));

        let Some(tree) = dm.tree.clone() else {
            // Analizando: progreso en el centro.
            let p = &dm.progress;
            let msg = format!(
                "Analizando «{}»…\n{} · {} · {} carpetas",
                dm.root.display(),
                format::size_human(p.bytes.load(Ordering::Relaxed)),
                format::count(p.files.load(Ordering::Relaxed), "archivo", "archivos"),
                format::group_thousands(p.dirs.load(Ordering::Relaxed))
            );
            ui.painter().text(area.center() - vec2(0.0, 14.0), Align2::CENTER_CENTER, msg, body(13.0), pal.text2);
            let b = Rect::from_center_size(area.center() + vec2(0.0, 30.0), vec2(90.0, 24.0));
            if ui.put(b, egui::Button::new("Cancelar").corner_radius(5.0)).clicked() {
                close = true;
            }
            ui.ctx().request_repaint_after(Duration::from_millis(120));
            if close || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.diskmap = None;
            }
            return;
        };
        let focus_node: &Node = {
            let mut n: &Node = &tree;
            for &i in &dm.focus {
                n = &n.children[i];
            }
            n
        };

        let resp = ui.interact(area, Id::unique(("mapa del disco", dm.tab)), Sense::click());
        let pointer = resp.hover_pos();
        let mut paint = Painting { painter: &ui.painter_at(area), pal: &pal, pointer, hover: None, stack: dm.focus.clone() };
        paint.draw(focus_node, area, 0);
        let hover = paint.hover.take();
        if let Some((_, r)) = &hover {
            ui.painter().rect_stroke(*r, CornerRadius::same(3), Stroke::new(2.0, pal.accent), StrokeKind::Inside);
        }
        dm.hover = hover.as_ref().map(|(p, _)| p.clone());

        // Detalle bajo el ratón.
        if let Some(path) = dm.hover.clone()
            && let Some(n) = dm.node(&path)
        {
            let parent = dm.node(&path[..path.len() - 1]).map_or(1, |p| p.size.max(1));
            let pct = n.size as f64 * 100.0 / parent as f64;
            let what = if n.kind == DIR { format!("Carpeta · {}", format::count(n.files, "archivo", "archivos")) } else if n.kind == REST { "Varios".into() } else { CATS[n.kind as usize].0.to_string() };
            let where_ = dm.disk_path(&path).map(|p| p.display().to_string()).unwrap_or_default();
            let name = n.name.to_string();
            let size = format::size_human(n.size);
            resp.clone().on_hover_ui_at_pointer(|ui| {
                ui.label(RichText::new(name).font(semibold(12.0)));
                ui.label(format!("{size} · {pct:.1} % de la carpeta"));
                ui.label(RichText::new(what).color(pal.text2));
                if !where_.is_empty() {
                    ui.label(RichText::new(where_).font(body(10.5)).color(pal.text3));
                }
            });
        }

        // Clic en una carpeta: entrar en ella. Doble clic en un archivo: mostrarlo en la lista.
        if resp.clicked()
            && let Some(path) = dm.hover.clone()
        {
            // Se entra en la carpeta de primer nivel bajo el ratón (la más externa).
            let top = &path[..dm.focus.len() + 1];
            if dm.node(top).is_some_and(|n| n.kind == DIR && !n.children.is_empty()) {
                dm.focus = top.to_vec();
            }
        }
        if resp.double_clicked()
            && let Some(path) = dm.hover.clone()
            && let Some(p) = dm.disk_path(&path)
            && dm.node(&path).is_some_and(|n| n.kind != DIR)
        {
            actions.push(Action::OpenLocation(p));
            close = true;
        }
        if resp.secondary_clicked() {
            dm.menu = dm.hover.clone();
        }
        let menu_path = dm.menu.clone();
        resp.context_menu(|ui| {
            ui.set_min_width(200.0);
            let Some(path) = menu_path.as_ref() else { return };
            let Some(p) = dm.disk_path(path) else {
                ui.label(RichText::new("Archivos pequeños o espacio del sistema").color(pal.text3));
                return;
            };
            let is_dir = dm.node(path).is_some_and(|n| n.kind == DIR);
            if is_dir && ui.button("Entrar en el mapa").clicked() {
                dm.focus = path.clone();
                ui.close();
            }
            if ui.button(if is_dir { "Abrir la carpeta" } else { "Mostrar en la carpeta" }).clicked() {
                actions.push(if is_dir { Action::Navigate(p.clone()) } else { Action::OpenLocation(p.clone()) });
                close = true;
                ui.close();
            }
            if !is_dir && ui.button("Abrir").clicked() {
                actions.push(Action::OpenPath(p.clone()));
                ui.close();
            }
            if ui.button("Copiar ruta").clicked() {
                ui.ctx().copy_text(p.display().to_string());
                ui.close();
            }
        });

        // Leyenda: color y total de cada tipo.
        let leg = Rect::from_min_max(pos2(full.left() + 10.0, full.bottom() - legend_h), full.max);
        let mut x = leg.left();
        let y = leg.center().y;
        // De mayor a menor: si no cabe todo, se ve lo que más ocupa.
        let mut cats: Vec<(usize, u64)> = (0..CATS.len()).map(|k| (k, dm.cats[k].load(Ordering::Relaxed))).filter(|c| c.1 > 0).collect();
        cats.sort_by(|a, b| b.1.cmp(&a.1));
        for (k, bytes) in cats {
            let name = CATS[k].0;
            let txt = format!("{name} {}", format::size_human(bytes));
            let g = ui.painter().layout_no_wrap(txt, body(10.5), pal.text2);
            if x + g.size().x + 20.0 > leg.right() {
                break;
            }
            ui.painter().rect_filled(Rect::from_center_size(pos2(x + 5.0, y), vec2(10.0, 10.0)), CornerRadius::same(2), cat_color(k as u8, 225));
            let w = g.size().x;
            ui.painter().galley(pos2(x + 14.0, y - g.size().y / 2.0), g, pal.text2);
            x += w + 22.0;
        }

        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Backspace));
        if esc && !ui.ctx().egui_wants_keyboard_input() {
            if dm.focus.pop().is_none() {
                close = true;
            }
        }
        if close {
            self.diskmap = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squarify_fills_the_rect() {
        let r = Rect::from_min_size(pos2(10.0, 20.0), vec2(600.0, 400.0));
        let vals = [500.0, 300.0, 120.0, 50.0, 20.0, 9.0, 1.0];
        let rects = squarify(&vals, r);
        assert_eq!(rects.len(), vals.len());
        let total: f64 = vals.iter().sum();
        for (v, q) in vals.iter().zip(&rects) {
            // Área proporcional y dentro del rectángulo.
            let want = v / total * 600.0 * 400.0;
            let got = (q.width() * q.height()) as f64;
            assert!((want - got).abs() / want < 0.01, "{want} vs {got}");
            assert!(r.expand(0.01).contains_rect(*q));
        }
        // Los grandes, razonablemente cuadrados.
        let a = rects[0].width() / rects[0].height();
        assert!((0.33..=3.0).contains(&a), "{a}");
    }

    #[test]
    fn scans_a_folder() {
        let d = std::env::temp_dir().join(format!("exr-mapa-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("fotos")).unwrap();
        std::fs::write(d.join("fotos/a.jpg"), vec![0u8; 5000]).unwrap();
        std::fs::write(d.join("peli.mp4"), vec![0u8; 20_000]).unwrap();
        for i in 0..(KEEP_FILES + 5) {
            std::fs::write(d.join(format!("n{i}.txt")), b"x").unwrap();
        }
        let prog = Progress::default();
        let cats: [AtomicU64; 9] = Default::default();
        let t = scan(&d, "raíz".into(), &prog, &AtomicBool::new(false), &cats);
        assert_eq!(t.size, 25_000 + KEEP_FILES as u64 + 5);
        assert_eq!(t.files, 2 + KEEP_FILES as u64 + 5);
        assert_eq!(&*t.children[0].name, "peli.mp4");
        assert_eq!(t.children[0].kind, 0);
        assert_eq!(t.main, 0);
        assert!(t.children.iter().any(|c| c.kind == REST && c.files == 6));
        assert_eq!(cats[1].load(Ordering::Relaxed), 5000);
        let _ = std::fs::remove_dir_all(&d);
    }
}
