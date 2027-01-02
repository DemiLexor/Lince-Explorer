//! Vista de columnas (Ctrl+3), como la del Finder: cada carpeta del camino en su columna, de la
//! unidad a la carpeta actual, y a la derecha lo que hay dentro de la carpeta seleccionada.
//! → entra en la carpeta seleccionada, ← vuelve a la de antes.
//!
//! La columna de la carpeta actual es la pestaña de siempre (selección, menú, renombrar…); las
//! demás son listados ligeros que se piden a un hilo y se guardan un rato.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{self, Align2, Color32, Id, PointerButton, Rect, Sense, Ui, pos2, vec2};

use super::ui::{body, ctx_dark_selection, galley_trunc, item_menu};
use super::{Action, ExplorerApp, Msg, icon_lookup, spawn};
use crate::win::icons::{IconKey, IconSize};

const COL_W: f32 = 236.0;
const ROW_H: f32 = 24.0;

/// Listados de las columnas que no son la carpeta actual: (nombre, es carpeta).
#[derive(Default)]
pub struct ColCache {
    map: HashMap<PathBuf, (Instant, Vec<(String, bool)>)>,
    pending: HashSet<PathBuf>,
}

impl ColCache {
    pub fn put(&mut self, dir: PathBuf, items: Vec<(String, bool)>) {
        self.pending.remove(&dir);
        if self.map.len() > 64 {
            // Se tira lo más viejo.
            if let Some(old) = self.map.iter().min_by_key(|(_, (t, _))| *t).map(|(k, _)| k.clone()) {
                self.map.remove(&old);
            }
        }
        self.map.insert(dir, (Instant::now(), items));
    }

    /// El primer elemento ya listado de una carpeta.
    pub fn first_of(&self, dir: &Path) -> Option<String> {
        self.map.get(dir).and_then(|(_, v)| v.first()).map(|(n, _)| n.clone())
    }
}

/// Lista una carpeta para una columna: carpetas primero y en orden natural.
fn list_dir(dir: &Path, hidden: bool) -> Vec<(String, bool)> {
    use crate::core::entry::ATTR_HIDDEN;
    let mut v: Vec<(String, bool)> = Vec::new();
    let _ = crate::win::listing::for_each_raw(dir, |d| {
        let e = crate::win::listing::entry_from(d);
        if hidden || (e.attrs & ATTR_HIDDEN == 0 && !e.name.starts_with('.')) {
            v.push((e.name.to_string(), e.is_dir()));
        }
        true
    });
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| crate::core::natsort::natural_cmp(&a.0, &b.0)));
    v
}

/// Las carpetas por encima de `p`, de la raíz hacia abajo (sin `p`).
pub fn ancestors(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = p.ancestors().skip(1).map(Path::to_path_buf).collect();
    v.reverse();
    v
}

enum Hit {
    /// Clic en `name` dentro de la columna de `dir`.
    Select(PathBuf, String),
    Open(PathBuf, String, bool),
}

impl ExplorerApp {
    /// El listado de `dir` para una columna (lo guardado, y se renueva detrás si es viejo).
    fn column(&mut self, dir: &Path) -> Option<Vec<(String, bool)>> {
        let stale = self.cols.map.get(dir).is_none_or(|(t, _)| t.elapsed() > Duration::from_secs(3));
        if stale && !self.cols.pending.contains(dir) {
            self.cols.pending.insert(dir.to_path_buf());
            let (tx, ctx, d, hidden) = (self.tx.clone(), self.ctx.clone(), dir.to_path_buf(), self.settings.show_hidden);
            spawn("columna", move || {
                let items = list_dir(&d, hidden);
                let _ = tx.send(Msg::ColumnList(d, items));
                ctx.request_repaint();
            });
        }
        self.cols.map.get(dir).map(|(_, v)| v.clone())
    }

    pub(super) fn file_columns(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let full = ui.max_rect();
        let tab_id = self.tab().id;
        let bg = ui.interact(full, Id::unique(("fondo", tab_id)), Sense::click());
        let modifiers = ui.input(|i| i.modifiers);
        let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
        let pal = self.pal.clone();
        let here = self.tab().path.clone();

        // Columnas: cada carpeta de arriba (con el siguiente paso marcado), la actual y, si hay
        // una carpeta seleccionada, lo que tiene dentro.
        let chain = ancestors(&here);
        let mut side: Vec<(PathBuf, Option<String>, Vec<(String, bool)>)> = Vec::new();
        for (k, dir) in chain.iter().enumerate() {
            let next = chain.get(k + 1).unwrap_or(&here);
            let mark = next.file_name().map(|n| n.to_string_lossy().into_owned());
            let items = self.column(dir).unwrap_or_default();
            side.push((dir.clone(), mark, items));
        }
        let child = {
            let t = self.tab();
            (t.selected.len() == 1)
                .then(|| *t.selected.iter().next().unwrap())
                .filter(|&i| t.items[i as usize].entry.is_dir())
                .map(|i| t.item_path(i))
        };
        let child_items = child.as_ref().map(|c| self.column(c).unwrap_or_default());

        let mut hit: Option<Hit> = None;
        let mut clicked: Option<(u32, bool)> = None;
        let mut double: Option<u32> = None;
        let mut ctx_actions: Vec<Action> = Vec::new();
        let n_cols = side.len() + 1 + usize::from(child.is_some());
        let width = (n_cols as f32 * COL_W).max(full.width());

        let ExplorerApp { tabs, active, icon_cache, icons, tags, settings, .. } = self;
        let t = &mut tabs[*active];
        egui::ScrollArea::horizontal().id_salt(("columnas", tab_id)).stick_to_right(true).auto_shrink(false).show(ui, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(width, full.height()), Sense::hover());
            let col_rect = |k: usize| Rect::from_min_size(pos2(area.left() + k as f32 * COL_W, area.top()), vec2(COL_W, area.height()));
            let (_, sel_fg) = ctx_dark_selection(focused, &pal);
            let path_bg = pal.sel_inactive;

            // Una fila: icono, nombre y ▸ si es carpeta.
            let row = |ui: &mut Ui, rect: Rect, dir: &Path, name: &str, is_dir: bool, state: u8, icon_cache: &mut HashMap<(IconKey, IconSize), Option<egui::TextureHandle>>| {
                // state: 0 nada, 1 seleccionado, 2 en el camino.
                if state == 1 {
                    pal.paint_selection(ui.painter(), rect.shrink2(vec2(5.0, 1.0)), focused, None);
                } else if state == 2 {
                    pal.paint_hover(ui.painter(), rect.shrink2(vec2(5.0, 1.0)), path_bg);
                }
                let fg = if state == 1 { sel_fg } else { pal.text };
                let ext = crate::core::entry::ext_of(name);
                let key = IconKey::for_entry(dir, name, is_dir, &ext);
                if let Some(tex) = icon_lookup(icon_cache, icons, key, IconSize::Small, None) {
                    let ir = Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(16.0, 16.0));
                    ui.painter().image(tex, ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                let g = galley_trunc(ui.painter(), name, body(12.5), fg, rect.width() - 56.0);
                ui.painter().galley(pos2(rect.left() + 34.0, rect.center().y - g.size().y / 2.0), g, fg);
                if is_dir {
                    ui.painter().text(pos2(rect.right() - 14.0, rect.center().y), Align2::CENTER_CENTER, "›", body(15.0), if state == 1 { sel_fg } else { pal.text3 });
                }
            };

            // Columnas que no son la actual.
            let draw_side = |ui: &mut Ui, k: usize, dir: &Path, mark: Option<&str>, items: &[(String, bool)], hit: &mut Option<Hit>, icon_cache: &mut HashMap<(IconKey, IconSize), Option<egui::TextureHandle>>| {
                let rect = col_rect(k);
                ui.painter().vline(rect.right(), rect.y_range(), egui::Stroke::new(1.0, pal.sep));
                let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt(("col", dir)));
                cu.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let mark_row = mark.and_then(|m| items.iter().position(|(n, _)| n.eq_ignore_ascii_case(m)));
                let mut sa = egui::ScrollArea::vertical().id_salt(("col-scroll", dir)).auto_shrink(false);
                if let Some(r) = mark_row
                    && !cu.ctx().data(|d| d.get_temp::<bool>(Id::unique(("col-visto", dir))).unwrap_or(false))
                {
                    // La primera vez, que se vea la carpeta del camino.
                    sa = sa.vertical_scroll_offset((r as f32 * ROW_H - rect.height() / 2.0).max(0.0));
                    cu.ctx().data_mut(|d| d.insert_temp(Id::unique(("col-visto", dir)), true));
                }
                sa.show_rows(&mut cu, ROW_H, items.len(), |ui, range| {
                    let top = ui.max_rect().top();
                    let start = range.start;
                    for r in range {
                        let (name, is_dir) = &items[r];
                        let rr = Rect::from_min_size(pos2(rect.left(), top + (r - start) as f32 * ROW_H), vec2(COL_W, ROW_H));
                        let resp = ui.interact(rr, Id::unique(("colfila", dir, r)), Sense::click());
                        if *is_dir {
                            super::dnd::folder(ui, rr, dir.join(name));
                        }
                        let state = if Some(r) == mark_row { 2 } else { 0 };
                        row(ui, rr, dir, name, *is_dir, state, icon_cache);
                        if resp.double_clicked() {
                            *hit = Some(Hit::Open(dir.to_path_buf(), name.clone(), *is_dir));
                        } else if resp.clicked() {
                            *hit = Some(Hit::Select(dir.to_path_buf(), name.clone()));
                        }
                    }
                });
            };

            for (k, (dir, mark, items)) in side.iter().enumerate() {
                draw_side(ui, k, dir, mark.as_deref(), items, &mut hit, icon_cache);
            }

            // La columna de la carpeta actual: la pestaña.
            let kcur = side.len();
            let rect = col_rect(kcur);
            ui.painter().vline(rect.right(), rect.y_range(), egui::Stroke::new(1.0, pal.sep));
            let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt(("col-actual", tab_id)));
            cu.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let total = t.view.len();
            let mut sa = egui::ScrollArea::vertical().id_salt(("col-actual", tab_id, here.clone())).auto_shrink(false);
            if let Some(row_i) = t.scroll_to.take() {
                let y0 = row_i as f32 * ROW_H;
                sa = sa.vertical_scroll_offset((y0 - rect.height() / 2.0).max(0.0));
            }
            sa.show_rows(&mut cu, ROW_H, total, |ui, range| {
                let top = ui.max_rect().top();
                let start = range.start;
                for r in range {
                    let i = t.view[r];
                    let rr = Rect::from_min_size(pos2(rect.left(), top + (r - start) as f32 * ROW_H), vec2(COL_W, ROW_H));
                    let resp = ui.interact(rr, Id::unique(("fila", t.id, i)), Sense::click_and_drag());
                    let it = &t.items[i as usize];
                    let name = it.entry.name.to_string();
                    let is_dir = it.entry.is_dir();
                    let full_path = t.item_path(i);
                    let selected = t.selected.contains(&i);
                    if is_dir {
                        super::dnd::folder(ui, rr, full_path.clone());
                    }
                    row(ui, rr, &here, &name, is_dir, if selected { 1 } else { 0 }, icon_cache);
                    let tagv = tags.get(&full_path);
                    if !tagv.is_empty() {
                        super::ui::draw_tag_dots(ui.painter(), pos2(rr.right() - 26.0 - tagv.len() as f32 * 7.0, rr.center().y), tagv, &settings.tags, pal.bg);
                    }
                    if resp.clicked() {
                        clicked = Some((i, false));
                    }
                    if resp.secondary_clicked() {
                        clicked = Some((i, true));
                    }
                    if resp.double_clicked() {
                        double = Some(i);
                    }
                    if resp.drag_started_by(PointerButton::Primary) {
                        ctx_actions.push(Action::DragOut(i));
                    }
                    if resp.secondary_clicked() && modifiers.shift {
                        ctx_actions.push(Action::ShellMenu(Vec::new()));
                    } else if !modifiers.shift {
                        resp.context_menu(|ui| {
                            item_menu(ui, &full_path, is_dir, false, &settings.tags, &[], &mut ctx_actions);
                        });
                    }
                }
            });

            // Lo que hay dentro de la carpeta seleccionada.
            if let (Some(c), Some(items)) = (&child, &child_items) {
                draw_side(ui, kcur + 1, c, None, items, &mut hit, icon_cache);
            }
        });

        match hit {
            Some(Hit::Select(dir, name)) => ctx_actions.push(Action::NavigateSelect(dir, name)),
            Some(Hit::Open(dir, name, is_dir)) => {
                let p = dir.join(&name);
                ctx_actions.push(if is_dir { Action::Navigate(p) } else { Action::OpenPath(p) });
            }
            None => {}
        }
        let (rename_done, rename_cancel) = (false, false);
        self.after_view(bg, clicked, double, None, modifiers, false, ctx_actions, rename_done, rename_cancel, full, actions);
    }
}

#[cfg(test)]
mod tests {
    use super::ancestors;
    use std::path::PathBuf;

    #[test]
    fn chain() {
        let a = ancestors(&PathBuf::from(r"C:\Users\ana\Downloads"));
        assert_eq!(a, vec![PathBuf::from(r"C:\"), PathBuf::from(r"C:\Users"), PathBuf::from(r"C:\Users\ana")]);
        assert!(ancestors(&PathBuf::from(r"D:\")).is_empty());
    }
}
