//! Lince Mini: con el atajo global (Ctrl+Alt+Espacio) aparece una ventanita de Lince encima de lo
//! que se esté usando (Premiere, Blender, un editor…). Se busca un archivo y se arrastra directo a
//! ese programa, sin cambiar de ventana ni abrir el explorador entero. Esc, o hacer clic fuera,
//! la deja como estaba (escondida o a su tamaño).
//!
//! Es la misma ventana de Lince, en pequeño: así no hay un segundo proceso ni otra ventana que
//! cargar, y aparece al instante.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{self, Align2, Color32, Id, Key, Modifiers, Rect, Sense, Ui, pos2, vec2};

use super::ui::{body, galley_trunc, glyph_font, semibold};
use super::{ExplorerApp, Msg, icon_lookup};
use crate::core::query::Matcher;
use crate::win::icons::{IconKey, IconSize};

/// Tamaño de la ventanita, en puntos.
pub const SIZE: (f32, f32) = (500.0, 560.0);
const ROW: f32 = 40.0;

pub struct Mini {
    pub query: String,
    /// Para qué texto son `files` (se descartan respuestas viejas).
    pub files_for: String,
    pub files: Vec<PathBuf>,
    pub searching: bool,
    /// Carpeta que se está viendo dentro de la ventanita (sin texto escrito).
    pub dir: Option<PathBuf>,
    pub listing: Vec<PathBuf>,
    /// Sin nada escrito ni carpeta: estante, recientes y lugares.
    pub home: Vec<PathBuf>,
    /// Si es carpeta y cuánto ocupa cada ruta que se enseña. Se averigua en otro hilo junto con la
    /// lista: la ventana nunca pregunta al disco (un USB dormido tarda segundos en contestar).
    pub info: HashMap<PathBuf, (bool, u64)>,
    /// Esperando lo que hay en `dir`.
    pub loading: bool,
    pub cursor: usize,
    pub picked: BTreeSet<usize>,
    prev: Option<crate::win::window::Placement>,
    opened: Instant,
    had_focus: bool,
    focus_field: bool,
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string())
}

/// Si es carpeta y su tamaño (con lo que ya da el listado, sin preguntar otra vez).
pub type Info = Vec<(PathBuf, bool, u64)>;

/// Lo que hay en una carpeta: primero las carpetas, por nombre. (En otro hilo.)
fn list_dir(dir: &Path, hidden: bool) -> Info {
    use std::os::windows::fs::MetadataExt;
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<(bool, String, PathBuf, u64)> = rd
        .flatten()
        .filter(|e| hidden || !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            if !hidden && m.file_attributes() & 0x6 != 0 {
                return None;
            }
            Some((!m.is_dir(), e.file_name().to_string_lossy().to_lowercase(), e.path(), m.len()))
        })
        .collect();
    v.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    v.into_iter().map(|(file, _, p, n)| (p, !file, n)).collect()
}

/// Si es carpeta y tamaño de cada ruta (las que ya no existen se quitan). (En otro hilo.)
fn stat_all(paths: Vec<PathBuf>) -> Info {
    paths.into_iter().filter_map(|p| std::fs::metadata(&p).ok().map(|m| (p, m.is_dir(), m.len()))).collect()
}

/// Sin índice de unidades: se busca por nombre en las carpetas personales (hasta cierto límite).
fn search_places(q: &str, roots: &[PathBuf], max: usize) -> Vec<PathBuf> {
    let q = q.to_lowercase();
    let mut out = Vec::new();
    let mut stack: Vec<(PathBuf, u8)> = roots.iter().map(|r| (r.clone(), 0)).collect();
    let mut seen = 0usize;
    while let Some((d, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            seen += 1;
            let n = e.file_name().to_string_lossy().to_lowercase();
            if n.starts_with('.') || n == "node_modules" {
                continue;
            }
            let p = e.path();
            if n.contains(&q) {
                out.push(p.clone());
                if out.len() >= max {
                    return out;
                }
            }
            if depth < 4 && e.file_type().is_ok_and(|t| t.is_dir()) {
                stack.push((p, depth + 1));
            }
        }
        if seen > 60_000 {
            break;
        }
    }
    out
}

impl ExplorerApp {
    /// El atajo global: abre Lince Mini, o lo cierra si ya está.
    pub(super) fn toggle_mini(&mut self) {
        if self.mini.is_some() {
            self.close_mini(false);
            return;
        }
        let Some(h) = self.hwnd else { return };
        let prev = crate::win::window::placement(h);
        let was_hidden = !prev.visible;
        // En las capturas de prueba, sin «siempre encima» ni quitar el foco a nadie.
        let demo = self.demo.is_some();
        crate::win::window::enter_mini(h, SIZE.0, SIZE.1, !demo);
        self.quicklook = false;
        self.palette = None;
        self.mini = Some(Mini {
            query: String::new(),
            files_for: String::new(),
            files: Vec::new(),
            searching: false,
            dir: None,
            listing: Vec::new(),
            home: Vec::new(),
            info: HashMap::new(),
            loading: false,
            cursor: 0,
            picked: BTreeSet::new(),
            prev: Some(prev),
            opened: Instant::now(),
            had_focus: false,
            focus_field: true,
        });
        // Estante, recientes y lugares: se comprueba en otro hilo cuáles existen.
        {
            let mut v: Vec<PathBuf> = self.shelf.items.iter().cloned().collect();
            for r in self.settings.recent.iter().take(8).chain(self.known.iter().map(|(_, p)| p)) {
                if !v.contains(r) {
                    v.push(r.clone());
                }
            }
            let (tx, c) = (self.tx.clone(), self.ctx.clone());
            super::spawn("lince mini", move || {
                let _ = tx.send(Msg::MiniListing(None, stat_all(v)));
                c.request_repaint();
            });
        }
        if was_hidden {
            // Se enseña con el primer fotograma ya pintado en pequeño (nunca se ve la ventana grande).
            self.bg.reveal = None;
            crate::gfx::show_with_next_frame();
        } else if !demo {
            crate::win::window::bring_to_front(h);
        }
        self.ctx.request_repaint();
    }

    /// Vuelve a como estaba. Con `full`, se queda la ventana entera a la vista (para seguir ahí).
    pub(super) fn close_mini(&mut self, full: bool) {
        let Some(m) = self.mini.take() else { return };
        let Some(h) = self.hwnd else { return };
        if let Some(mut p) = m.prev {
            if full {
                p.visible = true;
            }
            crate::win::window::leave_mini(h, &p, full);
            if full {
                crate::win::window::bring_to_front(h);
            } else if !p.visible {
                // Estaba en segundo plano: vuelve a estarlo (y suelta la memoria).
                self.bg.hide_pending = true;
            }
        }
        self.ctx.request_repaint();
    }

    fn mini_items(&self) -> Vec<PathBuf> {
        let Some(m) = &self.mini else { return Vec::new() };
        let q = m.query.trim();
        if !q.is_empty() {
            return if m.files_for == q { m.files.clone() } else { Vec::new() };
        }
        if m.dir.is_some() { m.listing.clone() } else { m.home.clone() }
    }

    fn mini_search(&mut self) {
        let Some(m) = self.mini.as_mut() else { return };
        let q = m.query.trim().to_string();
        if q.is_empty() || m.files_for == q || m.searching {
            return;
        }
        m.searching = true;
        let tx = self.tx.clone();
        let c = self.ctx.clone();
        let hidden = self.settings.show_hidden;
        let index = self.index.clone().filter(|i| i.any_ready());
        let scope = m.dir.clone();
        let mut roots: Vec<PathBuf> = scope.iter().cloned().collect();
        if roots.is_empty() {
            roots = self.known.iter().map(|(_, p)| p.clone()).collect();
        }
        super::spawn("lince mini", move || {
            let files = match (index, &scope) {
                (Some(index), None) => {
                    let hits: Vec<PathBuf> = Matcher::new(&q).and_then(|m| index.search_all(&m, hidden, 600)).unwrap_or_default().into_iter().map(|h| h.path).collect();
                    super::palette::rank_files(hits, 60)
                }
                (Some(index), Some(dir)) => Matcher::new(&q).and_then(|m| index.search(&m, dir, hidden, 60)).unwrap_or_default().into_iter().map(|h| h.path).collect(),
                _ => search_places(&q, &roots, 60),
            };
            let _ = tx.send(Msg::MiniFiles(q, stat_all(files)));
            c.request_repaint();
        });
    }

    pub(super) fn mini_files(&mut self, q: String, files: Info) {
        if let Some(m) = self.mini.as_mut() {
            m.searching = false;
            m.files_for = q;
            m.files = files.iter().map(|(p, _, _)| p.clone()).collect();
            m.info.extend(files.into_iter().map(|(p, d, n)| (p, (d, n))));
            m.cursor = 0;
            m.picked.clear();
        }
    }

    pub(super) fn mini_enter(&mut self, p: PathBuf) {
        if let Some(m) = self.mini.as_mut() {
            m.listing.clear();
            m.loading = true;
            m.dir = Some(p.clone());
            m.query.clear();
            m.files_for.clear();
            m.cursor = 0;
            m.picked.clear();
            m.focus_field = true;
        }
        let (tx, c, hidden) = (self.tx.clone(), self.ctx.clone(), self.settings.show_hidden);
        super::spawn("lince mini", move || {
            let v = list_dir(&p, hidden);
            let _ = tx.send(Msg::MiniListing(Some(p), v));
            c.request_repaint();
        });
    }

    /// Llegó lo que hay en una carpeta (o, con `None`, el inicio: estante, recientes y lugares).
    pub(super) fn mini_listing(&mut self, dir: Option<PathBuf>, items: Info) {
        let Some(m) = self.mini.as_mut() else { return };
        let paths: Vec<PathBuf> = items.iter().map(|(p, _, _)| p.clone()).collect();
        m.info.extend(items.into_iter().map(|(p, d, n)| (p, (d, n))));
        match dir {
            None => m.home = paths,
            Some(d) if m.dir.as_ref() == Some(&d) => {
                m.listing = paths;
                m.loading = false;
            }
            Some(_) => {}
        }
    }

    fn mini_back(&mut self) {
        let Some(d) = self.mini.as_ref().and_then(|m| m.dir.clone()) else { return };
        let up = d.parent().filter(|u| u.parent().is_some() || u.to_string_lossy().ends_with('\\')).map(Path::to_path_buf);
        match up.filter(|u| *u != d) {
            Some(u) => self.mini_enter(u),
            None => {
                if let Some(m) = self.mini.as_mut() {
                    m.dir = None;
                    m.cursor = 0;
                    m.picked.clear();
                }
            }
        }
    }

    /// Lo que hay que arrastrar: lo marcado con Ctrl, o la fila bajo el ratón.
    fn mini_drag(&mut self, items: &[PathBuf], row: usize) {
        let Some(m) = &self.mini else { return };
        let paths: Vec<PathBuf> = if m.picked.contains(&row) { m.picked.iter().filter_map(|&i| items.get(i).cloned()).collect() } else { items.get(row).cloned().into_iter().collect() };
        if paths.is_empty() {
            return;
        }
        // Mientras dura el arrastre la ventana no pinta: al soltar en otro programa, este se
        // queda delante y Lince Mini se cierra solo (pierde el foco).
        crate::win::shellmenu::drag_out_any(&paths);
    }

    fn mini_open(&mut self, p: PathBuf, in_lince: bool) {
        let is_dir = self.mini.as_ref().and_then(|m| m.info.get(&p)).map_or_else(|| p.is_dir(), |i| i.0);
        if in_lince {
            self.close_mini(true);
            let (dir, name) = if is_dir { (p.clone(), None) } else { (p.parent().map(Path::to_path_buf).unwrap_or_default(), Some(name_of(&p))) };
            match name {
                Some(n) => self.apply(super::Action::NavigateSelect(dir, n)),
                None => self.apply(super::Action::Navigate(dir)),
            }
        } else if is_dir {
            self.mini_enter(p);
        } else {
            if let Err(e) = crate::win::shell::open(&p) {
                self.notify(e, true);
            }
            self.close_mini(false);
        }
    }

    pub(super) fn mini_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let pal = self.pal.clone();
        self.mini_search();
        let items = self.mini_items();
        let Some(m) = self.mini.as_mut() else { return };

        // Se cierra al hacer clic en otro programa (y al soltar lo arrastrado en él).
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if focused {
            m.had_focus = true;
        } else if m.had_focus && m.opened.elapsed() > Duration::from_millis(400) && self.demo.is_none() {
            self.close_mini(false);
            return;
        }
        m.cursor = m.cursor.min(items.len().saturating_sub(1));

        let mut open: Option<(PathBuf, bool)> = None;
        let (mut close, mut back, mut drag) = (false, false, None::<usize>);
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::Escape) {
                if m.dir.is_some() && m.query.is_empty() {
                    back = true;
                } else if !m.query.is_empty() {
                    m.query.clear();
                } else {
                    close = true;
                }
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) && !items.is_empty() {
                m.cursor = (m.cursor + 1).min(items.len() - 1);
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                m.cursor = m.cursor.saturating_sub(1);
            }
            if i.consume_key(Modifiers::COMMAND, Key::Enter) {
                open = items.get(m.cursor).map(|p| (p.clone(), true));
            } else if i.consume_key(Modifiers::NONE, Key::Enter) {
                open = items.get(m.cursor).map(|p| (p.clone(), false));
            }
            if i.consume_key(Modifiers::ALT, Key::ArrowLeft) {
                back = true;
            }
        });

        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, pal.bg);
        // Cabecera: se arrastra la ventanita por ella.
        let head = Rect::from_min_size(full.min, vec2(full.width(), 58.0));
        let hr = ui.interact(head, Id::unique("mini-cabecera"), Sense::click_and_drag());
        if hr.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        ui.painter().rect_filled(head, 0.0, pal.toolbar);
        ui.painter().hline(head.x_range(), head.bottom(), egui::Stroke::new(1.0, pal.sep));
        let field = Rect::from_min_max(head.min + vec2(14.0, 12.0), pos2(head.right() - 92.0, head.bottom() - 12.0));
        ui.painter().rect_filled(field, 8.0, pal.control);
        ui.painter().text(pos2(field.left() + 16.0, field.center().y), Align2::CENTER_CENTER, '\u{E721}', glyph_font(14.0), pal.text2);
        let hint = match &m.dir {
            Some(d) => format!("Buscar en «{}»", name_of(d)),
            None => "Busca un archivo y arrástralo a tu programa".into(),
        };
        let te = ui.put(
            Rect::from_min_max(pos2(field.left() + 30.0, field.top() + 3.0), pos2(field.right() - 8.0, field.bottom() - 3.0)),
            egui::TextEdit::singleline(&mut m.query).frame(egui::Frame::NONE).font(body(15.0)).hint_text(hint).desired_width(f32::INFINITY).align(Align2::LEFT_CENTER),
        );
        if std::mem::take(&mut m.focus_field) {
            te.request_focus();
        }
        if te.changed() {
            m.cursor = 0;
            m.picked.clear();
        }
        // Botones: abrir en Lince y cerrar.
        let b1 = Rect::from_center_size(pos2(head.right() - 62.0, head.center().y), vec2(30.0, 30.0));
        let b2 = Rect::from_center_size(pos2(head.right() - 28.0, head.center().y), vec2(30.0, 30.0));
        for (r, g, tip, which) in [(b1, '\u{E8A7}', "Abrir en Lince (Ctrl+Intro)", 0), (b2, '\u{E711}', "Cerrar (Esc)", 1)] {
            let resp = ui.interact(r, Id::unique(("mini-boton", which)), Sense::click()).on_hover_text(tip);
            if resp.hovered() {
                ui.painter().rect_filled(r, 6.0, pal.control_hover);
            }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, g, glyph_font(13.0), pal.text2);
            if resp.clicked() {
                if which == 0 {
                    let target = items.get(m.cursor).cloned().or_else(|| m.dir.clone()).unwrap_or_else(|| self.tabs[self.active].path.clone());
                    open = Some((target, true));
                } else {
                    close = true;
                }
            }
        }

        // Dónde se está: la carpeta, con «atrás».
        let mut top = head.bottom() + 6.0;
        let title = match (&m.dir, m.query.trim().is_empty()) {
            (Some(d), true) => Some(d.display().to_string()),
            (_, false) if m.searching && m.files_for != m.query.trim() => Some("Buscando…".into()),
            (_, false) => Some(format!("{} resultado(s)", items.len())),
            (None, true) => Some("Estante, recientes y lugares".into()),
        };
        if let Some(t) = title {
            let r = Rect::from_min_size(pos2(full.left(), top), vec2(full.width(), 24.0));
            let mut x = r.left() + 16.0;
            if m.dir.is_some() {
                let br = Rect::from_center_size(pos2(x + 8.0, r.center().y), vec2(22.0, 22.0));
                let resp = ui.interact(br, Id::unique("mini-atras"), Sense::click()).on_hover_text("Atrás (Alt+←)");
                if resp.hovered() {
                    ui.painter().rect_filled(br, 5.0, pal.control_hover);
                }
                ui.painter().text(br.center(), Align2::CENTER_CENTER, '\u{E72B}', glyph_font(11.0), pal.text2);
                back |= resp.clicked();
                x += 24.0;
            }
            let g = galley_trunc(ui.painter(), &t, semibold(11.5), pal.text3, r.right() - x - 16.0);
            ui.painter().galley(pos2(x, r.center().y - g.size().y / 2.0), g, pal.text3);
            top = r.bottom() + 2.0;
        }

        // La lista.
        let foot_h = 30.0;
        let list = Rect::from_min_max(pos2(full.left(), top), pos2(full.right(), full.bottom() - foot_h));
        let icon_cache = &mut self.icon_cache;
        let icons = &self.icons;
        let shelf: Vec<PathBuf> = self.shelf.items.iter().cloned().collect();
        let mut clicked: Option<(usize, bool)> = None;
        let mut double: Option<usize> = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
            if items.is_empty() {
                let msg = if m.loading && m.query.trim().is_empty() { "Cargando…" } else if m.query.trim().is_empty() { "Carpeta vacía" } else if m.searching { "" } else { "Nada con ese nombre" };
                ui.painter().text(list.center() - vec2(0.0, 30.0), Align2::CENTER_CENTER, msg, body(13.0), pal.text3);
                return;
            }
            egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, ROW, items.len(), |ui, range| {
                for i in range {
                    let p = &items[i];
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click_and_drag());
                    let inner = rect.shrink2(vec2(8.0, 2.0));
                    let on = i == m.cursor;
                    if m.picked.contains(&i) {
                        ui.painter().rect_filled(inner, 7.0, pal.accent.gamma_multiply(0.28));
                    } else if on {
                        ui.painter().rect_filled(inner, 7.0, pal.control);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(inner, 7.0, pal.control.gamma_multiply(0.6));
                    }
                    let (is_dir, size) = m.info.get(p).copied().unwrap_or((false, 0));
                    let name = name_of(p);
                    let ext = crate::core::entry::ext_of(&name);
                    let key = IconKey::for_entry(p.parent().unwrap_or(p), &name, is_dir, &ext);
                    let key = if p.parent().is_none() { IconKey::Path(p.clone()) } else { key };
                    let ir = Rect::from_center_size(pos2(inner.left() + 20.0, inner.center().y), vec2(24.0, 24.0));
                    if let Some(tex) = icon_lookup(icon_cache, icons, key, IconSize::Small, None) {
                        ui.painter().image(tex, ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                    }
                    let tx = inner.left() + 42.0;
                    let w = inner.right() - tx - 10.0;
                    let g = galley_trunc(ui.painter(), &name, body(13.5), pal.text, w);
                    ui.painter().galley(pos2(tx, inner.top() + 3.0), g, pal.text);
                    let browsing = m.dir.is_some() && m.query.trim().is_empty();
                    let sub = if browsing {
                        if is_dir { "Carpeta".to_string() } else { crate::core::format::size_human(size) }
                    } else if shelf.contains(p) { format!("En el estante · {}", p.parent().map(|d| d.display().to_string()).unwrap_or_default()) } else { p.parent().map(|d| d.display().to_string()).unwrap_or_else(|| "Unidad".into()) };
                    let g = galley_trunc(ui.painter(), &sub, body(11.0), pal.text3, w);
                    ui.painter().galley(pos2(tx, inner.bottom() - 3.0 - g.size().y), g, pal.text3);
                    if is_dir {
                        ui.painter().text(pos2(inner.right() - 10.0, inner.center().y), Align2::CENTER_CENTER, '\u{E76C}', glyph_font(10.0), pal.text3);
                    }
                    if resp.drag_started_by(egui::PointerButton::Primary) {
                        drag = Some(i);
                    }
                    if resp.double_clicked() {
                        double = Some(i);
                    } else if resp.clicked() {
                        clicked = Some((i, ui.input(|i| i.modifiers.command)));
                    }
                    if on && std::mem::take(&mut m.focus_field) {
                        resp.scroll_to_me(None);
                    }
                }
            });
        });

        // Pie: cómo se usa.
        let foot = Rect::from_min_max(pos2(full.left(), full.bottom() - foot_h), full.max);
        ui.painter().hline(foot.x_range(), foot.top(), egui::Stroke::new(1.0, pal.sep));
        let n = m.picked.len();
        let tip = if n > 1 { format!("{n} elegidos: arrástralos juntos · Esc cierra") } else { "Arrastra a cualquier programa · Intro abre · Ctrl+Intro: en Lince · Esc cierra".into() };
        ui.painter().text(pos2(foot.left() + 14.0, foot.center().y), Align2::LEFT_CENTER, tip, body(11.0), pal.text3);

        if let Some((i, add)) = clicked {
            m.cursor = i;
            if add {
                if !m.picked.remove(&i) {
                    m.picked.insert(i);
                }
            } else {
                m.picked.clear();
            }
        }
        if let Some(i) = double {
            open = items.get(i).map(|p| (p.clone(), false));
        }
        if let Some(i) = drag {
            self.mini_drag(&items, i);
        } else if let Some((p, in_lince)) = open {
            self.mini_open(p, in_lince);
        } else if back {
            self.mini_back();
        } else if close {
            self.close_mini(false);
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
