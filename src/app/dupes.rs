//! Buscar archivos duplicados en una carpeta (con sus subcarpetas): mismo nombre, mismo tamaño y
//! el mismo contenido. Se comparan en tres pasos para no leer de más: nombre+tamaño, una huella
//! del principio y el final, y la huella completa (xxh3 de 128 bits) solo de los que aún coinciden.
//! Con «solo contenido» se ignora el nombre.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{self, Align, Color32, CornerRadius, Layout, RichText, Sense, Stroke, Ui, pos2, vec2};
use rayon::prelude::*;

use super::ui::{body, semibold};
use super::{Action, ExplorerApp, Msg};
use crate::core::entry::{ATTR_REPARSE, Entry};
use crate::core::format;

pub struct Copy {
    pub path: PathBuf,
    pub modified: i64,
    pub marked: bool,
}

pub struct Group {
    pub name: String,
    pub size: u64,
    pub copies: Vec<Copy>,
}

impl Group {
    fn wasted(&self) -> u64 {
        self.size * (self.copies.len() as u64 - 1)
    }
}

#[derive(Default)]
pub struct Progress {
    /// 0 = listando, 1 = comparando el principio, 2 = comparando todo.
    pub phase: AtomicU8,
    pub files: AtomicU64,
    pub hashed: AtomicU64,
    pub to_hash: AtomicU64,
}

/// Todos los archivos (no vacíos) bajo `dir`, sin seguir uniones ni enlaces.
fn walk(dir: &Path, hidden: bool, prog: &Progress, cancel: &AtomicBool) -> Vec<(PathBuf, Entry)> {
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    let _ = crate::win::listing::for_each_raw(dir, |d| {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        let e = crate::win::listing::entry_from(d);
        if !hidden && (e.is_hidden() || e.name.starts_with('.')) {
            return true;
        }
        if e.is_dir() {
            if e.attrs & ATTR_REPARSE == 0 {
                dirs.push(dir.join(&*e.name));
            }
        } else if e.size > 0 {
            files.push((dir.to_path_buf(), e));
        }
        true
    });
    prog.files.fetch_add(files.len() as u64, Ordering::Relaxed);
    let sub: Vec<Vec<(PathBuf, Entry)>> = dirs.par_iter().map(|d| walk(d, hidden, prog, cancel)).collect();
    for s in sub {
        files.extend(s);
    }
    files
}

const EDGE: u64 = 64 * 1024;

/// Huella del principio y el final (todo, si es pequeño).
fn quick_hash(p: &Path, size: u64) -> Option<u128> {
    let mut f = std::fs::File::open(crate::win::wide::long_path(p)).ok()?;
    let mut h = xxhash_rust::xxh3::Xxh3::new();
    let mut buf = vec![0u8; EDGE as usize];
    let n = f.read(&mut buf).ok()?;
    h.update(&buf[..n]);
    if size > 2 * EDGE {
        f.seek(SeekFrom::End(-(EDGE as i64))).ok()?;
        let n = f.read(&mut buf).ok()?;
        h.update(&buf[..n]);
    }
    Some(h.digest128())
}

fn full_hash(p: &Path, prog: &Progress, cancel: &AtomicBool) -> Option<u128> {
    let mut f = std::fs::File::open(crate::win::wide::long_path(p)).ok()?;
    let mut h = xxhash_rust::xxh3::Xxh3::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        prog.hashed.fetch_add(n as u64, Ordering::Relaxed);
    }
    Some(h.digest128())
}

/// Reparte cada grupo según `key` y se queda con los subgrupos de dos o más.
fn regroup<K: std::hash::Hash + Eq + Send>(groups: Vec<Vec<(PathBuf, Entry)>>, key: impl Fn(&Path, &Entry) -> Option<K> + Sync) -> Vec<Vec<(PathBuf, Entry)>> {
    groups
        .into_par_iter()
        .flat_map_iter(|g| {
            let mut m: HashMap<K, Vec<(PathBuf, Entry)>> = HashMap::new();
            for (dir, e) in g {
                if let Some(k) = key(&dir.join(&*e.name), &e) {
                    m.entry(k).or_default().push((dir, e));
                }
            }
            m.into_values().filter(|v| v.len() > 1)
        })
        .collect()
}

pub fn find(root: &Path, by_name: bool, hidden: bool, prog: &Progress, cancel: &AtomicBool) -> Vec<Group> {
    let files = walk(root, hidden, prog, cancel);
    // 1. Mismo tamaño (y mismo nombre, sin distinguir mayúsculas).
    let mut first: HashMap<(String, u64), Vec<(PathBuf, Entry)>> = HashMap::new();
    for (dir, e) in files {
        let name = if by_name { e.name.to_lowercase() } else { String::new() };
        first.entry((name, e.size)).or_default().push((dir, e));
    }
    let groups: Vec<_> = first.into_values().filter(|v| v.len() > 1).collect();
    if cancel.load(Ordering::Relaxed) {
        return Vec::new();
    }
    // 2. El principio y el final.
    prog.phase.store(1, Ordering::Relaxed);
    let groups = regroup(groups, |p, e| (!cancel.load(Ordering::Relaxed)).then(|| quick_hash(p, e.size)).flatten());
    // 3. Todo el contenido (si es más que lo ya leído).
    prog.phase.store(2, Ordering::Relaxed);
    let total: u64 = groups.iter().flat_map(|g| g.iter()).filter(|(_, e)| e.size > 2 * EDGE).map(|(_, e)| e.size).sum();
    prog.to_hash.store(total, Ordering::Relaxed);
    let groups = regroup(groups, |p, e| if e.size <= 2 * EDGE { Some(0) } else { full_hash(p, prog, cancel) });
    if cancel.load(Ordering::Relaxed) {
        return Vec::new();
    }
    let mut out: Vec<Group> = groups
        .into_iter()
        .map(|mut g| {
            g.sort_by_key(|(_, e)| e.modified);
            Group {
                name: g[0].1.name.to_string(),
                size: g[0].1.size,
                copies: g.into_iter().map(|(dir, e)| Copy { path: dir.join(&*e.name), modified: e.modified, marked: false }).collect(),
            }
        })
        .collect();
    out.sort_by(|a, b| b.wasted().cmp(&a.wasted()).then_with(|| a.name.cmp(&b.name)));
    out
}

pub struct Dupes {
    pub tab: u64,
    pub root: PathBuf,
    pub by_name: bool,
    progress: Arc<Progress>,
    cancel: Arc<AtomicBool>,
    result: Arc<Mutex<Option<Vec<Group>>>>,
    pub groups: Option<Vec<Group>>,
    started: Instant,
    took: Option<Duration>,
    /// Borrando: las rutas que se mandaron a la Papelera (para quitarlas de la lista al acabar).
    pub removing: Option<Vec<PathBuf>>,
}

impl Drop for Dupes {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Dupes {
    pub fn start(tab: u64, root: PathBuf, by_name: bool, hidden: bool, ctx: egui::Context) -> Dupes {
        let progress = Arc::new(Progress::default());
        let cancel = Arc::new(AtomicBool::new(false));
        let result = Arc::new(Mutex::new(None));
        let (p, c, r, dir) = (progress.clone(), cancel.clone(), result.clone(), root.clone());
        std::thread::Builder::new()
            .name("duplicados".into())
            .spawn(move || {
                let g = find(&dir, by_name, hidden, &p, &c);
                if !c.load(Ordering::Relaxed) {
                    *r.lock().unwrap() = Some(g);
                }
                ctx.request_repaint();
            })
            .expect("hilo de duplicados");
        Dupes { tab, root, by_name, progress, cancel, result, groups: None, started: Instant::now(), took: None, removing: None }
    }

    fn marked(&self) -> (usize, u64) {
        let g = self.groups.as_deref().unwrap_or_default();
        g.iter().flat_map(|g| g.copies.iter().filter(|c| c.marked).map(move |_| g.size)).fold((0, 0), |(n, s), z| (n + 1, s + z))
    }

    /// Marca todas las copias menos una de cada grupo (la más antigua o la más reciente).
    fn mark_all_but(&mut self, keep_oldest: bool) {
        for g in self.groups.iter_mut().flatten() {
            let keep = if keep_oldest { 0 } else { g.copies.len() - 1 };
            for (i, c) in g.copies.iter_mut().enumerate() {
                c.marked = i != keep;
            }
        }
    }

    /// Quita de la lista lo que ya se borró (y los grupos que se quedan con una sola copia).
    pub fn removed(&mut self, gone: &HashSet<PathBuf>) {
        if let Some(gs) = self.groups.as_mut() {
            for g in gs.iter_mut() {
                g.copies.retain(|c| !gone.contains(&c.path));
            }
            gs.retain(|g| g.copies.len() > 1);
        }
    }
}

impl ExplorerApp {
    pub(super) fn open_dupes(&mut self, root: PathBuf, by_name: bool) {
        let tab = self.tab().id;
        self.diskmap = None;
        self.dupes = Some(Dupes::start(tab, root, by_name, self.settings.show_hidden, self.ctx.clone()));
    }

    pub(super) fn showing_dupes(&self) -> bool {
        self.dupes.as_ref().is_some_and(|d| d.tab == self.tab().id)
    }

    pub(super) fn dupes_view(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let tx = self.tx.clone();
        let Some(dd) = self.dupes.as_mut() else { return };
        if dd.groups.is_none()
            && let Some(g) = dd.result.lock().unwrap().take()
        {
            dd.groups = Some(g);
            dd.took = Some(dd.started.elapsed());
        }
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, pal.bg);
        let mut close = false;
        let mut restart: Option<bool> = None;

        // Cabecera.
        let head = egui::Rect::from_min_size(full.min, vec2(full.width(), 34.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(head.shrink2(vec2(10.0, 0.0))), |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(RichText::new("\u{E8C8}").font(super::ui::glyph_font(14.0)).color(pal.accent));
                let where_ = dd.root.file_name().map_or_else(|| dd.root.display().to_string(), |n| n.to_string_lossy().into_owned());
                ui.label(RichText::new(format!("Duplicados en «{where_}»")).font(semibold(12.5)).color(pal.text));
                let mut by_name = dd.by_name;
                if ui.checkbox(&mut by_name, "Mismo nombre").on_hover_text("Quítalo para encontrar copias con otro nombre (solo contenido)").changed() {
                    restart = Some(by_name);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(egui::Button::new("Cerrar").corner_radius(5.0)).on_hover_text("Volver a la lista (Esc)").clicked() {
                        close = true;
                    }
                    if dd.groups.is_some() && ui.add(egui::Button::new("Volver a buscar").corner_radius(5.0)).clicked() {
                        restart = Some(dd.by_name);
                    }
                    if let (Some(g), Some(t)) = (dd.groups.as_deref(), dd.took) {
                        let copies: usize = g.iter().map(|g| g.copies.len() - 1).sum();
                        let wasted: u64 = g.iter().map(Group::wasted).sum();
                        ui.label(
                            RichText::new(format!("{} · {} de sobra · {}", format::count(copies as u64, "copia", "copias"), format::size_human(wasted), format::duration(t)))
                                .font(body(11.0))
                                .color(pal.text2),
                        );
                    }
                });
            });
        });
        ui.painter().hline(full.x_range(), head.bottom(), Stroke::new(1.0, pal.sep));
        let foot_h = 42.0;
        let area = egui::Rect::from_min_max(pos2(full.left(), head.bottom() + 1.0), pos2(full.right(), full.bottom() - foot_h));

        let Some(groups) = dd.groups.as_mut() else {
            let p = &dd.progress;
            let msg = match p.phase.load(Ordering::Relaxed) {
                0 => format!("Buscando archivos… {}", format::group_thousands(p.files.load(Ordering::Relaxed))),
                1 => format!("Comparando {} archivos…", format::group_thousands(p.files.load(Ordering::Relaxed))),
                _ => {
                    let (a, b) = (p.hashed.load(Ordering::Relaxed), p.to_hash.load(Ordering::Relaxed).max(1));
                    format!("Comparando el contenido… {} de {} ({:.0} %)", format::size_human(a), format::size_human(b), a as f64 * 100.0 / b as f64)
                }
            };
            ui.painter().text(area.center() - vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, msg, body(13.0), pal.text2);
            if ui.put(egui::Rect::from_center_size(area.center() + vec2(0.0, 24.0), vec2(90.0, 24.0)), egui::Button::new("Cancelar").corner_radius(5.0)).clicked() {
                close = true;
            }
            ui.ctx().request_repaint_after(Duration::from_millis(120));
            if close || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.dupes = None;
            }
            if let Some(b) = restart {
                let root = self.dupes.as_ref().map(|d| d.root.clone());
                if let Some(r) = root {
                    self.open_dupes(r, b);
                }
            }
            return;
        };

        // Lista de grupos.
        let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink2(vec2(12.0, 6.0))));
        if groups.is_empty() {
            body_ui.add_space(60.0);
            body_ui.vertical_centered(|ui| {
                ui.label(RichText::new("No hay duplicados").font(semibold(16.0)).color(pal.text));
                ui.label(RichText::new(if dd.by_name { "Ningún archivo se repite con el mismo nombre, tamaño y contenido." } else { "Ningún archivo tiene el mismo contenido que otro." }).color(pal.text2));
            });
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(&mut body_ui, |ui| {
            for (gi, g) in groups.iter_mut().enumerate() {
                ui.add_space(if gi == 0 { 2.0 } else { 10.0 });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&g.name).font(semibold(12.5)).color(pal.text));
                    ui.label(RichText::new(format!("{} · {} copias", format::size_human(g.size), g.copies.len())).font(body(11.0)).color(pal.text2));
                });
                let frame = egui::Frame::new().fill(pal.control.gamma_multiply(0.5)).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin::symmetric(8, 4));
                frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let n = g.copies.len();
                    for (ci, c) in g.copies.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.marked, "");
                            let folder = c.path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                            let r = ui.add(egui::Label::new(RichText::new(folder).font(body(12.0)).color(pal.text)).truncate().sense(Sense::click()));
                            if r.clicked() {
                                c.marked = !c.marked;
                            }
                            if r.double_clicked() {
                                actions.push(Action::OpenLocation(c.path.clone()));
                            }
                            let p = c.path.clone();
                            r.on_hover_text(p.display().to_string()).context_menu(|ui| {
                                if ui.button("Mostrar en la carpeta").clicked() {
                                    actions.push(Action::OpenLocation(p.clone()));
                                    ui.close();
                                }
                                if ui.button("Abrir").clicked() {
                                    actions.push(Action::OpenPath(p.clone()));
                                    ui.close();
                                }
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let tag = if ci == 0 && n > 1 { " · la más antigua" } else if ci + 1 == n { " · la más reciente" } else { "" };
                                ui.label(RichText::new(format!("{}{tag}", format::date(c.modified))).font(body(11.0)).color(pal.text3));
                            });
                        });
                    }
                });
            }
        });

        // Pie: marcar y mandar a la Papelera.
        let foot = egui::Rect::from_min_max(pos2(full.left(), full.bottom() - foot_h), full.max);
        ui.painter().hline(full.x_range(), foot.top(), Stroke::new(1.0, pal.sep));
        let (marked, bytes) = dd.marked();
        let mut keep: Option<bool> = None;
        let mut clear = false;
        let mut delete = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(foot.shrink2(vec2(12.0, 0.0))), |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(RichText::new("Marcar copias:").color(pal.text2));
                if ui.button("Dejar la más antigua").clicked() {
                    keep = Some(true);
                }
                if ui.button("Dejar la más reciente").clicked() {
                    keep = Some(false);
                }
                if ui.button("Ninguna").clicked() {
                    clear = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let busy = dd.removing.is_some();
                    let label = if busy { "Moviendo…".to_string() } else { format!("A la Papelera: {marked} · {}", format::size_human(bytes)) };
                    let b = egui::Button::new(RichText::new(label).color(if marked > 0 && !busy { Color32::WHITE } else { pal.text3 }))
                        .fill(if marked > 0 && !busy { pal.red } else { pal.control })
                        .corner_radius(6.0);
                    if ui.add_enabled(marked > 0 && !busy, b).clicked() {
                        delete = true;
                    }
                });
            });
        });
        if let Some(k) = keep {
            dd.mark_all_but(k);
        }
        if clear {
            for g in dd.groups.iter_mut().flatten() {
                for c in &mut g.copies {
                    c.marked = false;
                }
            }
        }
        if delete {
            // Nunca todas las copias de un grupo: siempre queda al menos una.
            let mut paths = Vec::new();
            for g in dd.groups.iter().flatten() {
                let m: Vec<&Copy> = g.copies.iter().filter(|c| c.marked).collect();
                let take = if m.len() == g.copies.len() { &m[1..] } else { &m[..] };
                paths.extend(take.iter().map(|c| c.path.clone()));
            }
            dd.removing = Some(paths.clone());
            std::thread::spawn(move || {
                let r = crate::win::shell::recycle(&paths);
                let _ = tx.send(Msg::DupesRemoved(paths, r));
            });
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && !ui.ctx().egui_wants_keyboard_input() {
            close = true;
        }
        if close {
            self.dupes = None;
        } else if let Some(b) = restart {
            let root = dd.root.clone();
            self.open_dupes(root, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_true_duplicates_only() {
        let d = std::env::temp_dir().join(format!("exr-dup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for s in ["a", "b", "c", "a/x"] {
            std::fs::create_dir_all(d.join(s)).unwrap();
        }
        let big: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        let mut big2 = big.clone();
        big2[150_000] ^= 1; // mismo tamaño, mismo principio y final, distinto en medio
        std::fs::write(d.join("a/foto.jpg"), &big).unwrap();
        std::fs::write(d.join("b/FOTO.jpg"), &big).unwrap();
        std::fs::write(d.join("c/foto.jpg"), &big2).unwrap();
        std::fs::write(d.join("a/x/nota.txt"), "hola").unwrap();
        std::fs::write(d.join("b/nota.txt"), "hola").unwrap();
        std::fs::write(d.join("c/otra.txt"), "hola").unwrap(); // mismo contenido, otro nombre
        std::fs::write(d.join("c/vacio.txt"), "").unwrap();
        std::fs::write(d.join("a/vacio.txt"), "").unwrap();

        let no = AtomicBool::new(false);
        let g = find(&d, true, true, &Progress::default(), &no);
        assert_eq!(g.len(), 2, "{:?}", g.iter().map(|g| &g.name).collect::<Vec<_>>());
        assert_eq!(g[0].copies.len(), 2); // las fotos (más espacio de sobra) primero
        assert!(g[0].copies.iter().all(|c| !c.path.starts_with(d.join("c"))));
        assert_eq!(g[1].copies.len(), 2);

        // Solo contenido: las tres notas juntas.
        let g = find(&d, false, true, &Progress::default(), &no);
        assert!(g.iter().any(|g| g.size == 4 && g.copies.len() == 3));
        let _ = std::fs::remove_dir_all(&d);
    }
}
