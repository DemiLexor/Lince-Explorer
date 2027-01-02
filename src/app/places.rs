//! Dos lugares que no son carpetas: «Este equipo» (las unidades con su espacio y las carpetas
//! del usuario, lo que abre Win+E) y la Papelera (lo borrado en todas las unidades, para
//! restaurarlo o eliminarlo para siempre). Usan los mismos nombres que el shell de Windows
//! (`shell:MyComputerFolder`, `shell:RecycleBinFolder`), que también se pueden escribir en la
//! barra de dirección.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{self, Key, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

use super::tab::{Item, Mode};
use super::ui::{alert, alert_icon, body, galley_trunc, glyph_font, semibold, wide_button};
use super::{Action, ExplorerApp, Msg, spawn};
use crate::core::entry::{ATTR_DIRECTORY, Entry};
use crate::core::format::size_human;
use crate::win::drives::DriveKind;
use crate::win::trash::{self, Trashed};

/// Un borrado para siempre en marcha.
pub struct PurgeRun {
    pub p: Arc<trash::Purge>,
    pub total: usize,
    pub bytes: u64,
    pub all: bool,
    pub started: std::time::Instant,
}

pub const COMPUTER: &str = "shell:MyComputerFolder";
pub const TRASH: &str = "shell:RecycleBinFolder";

pub fn mode_for(p: &Path) -> Mode {
    match p.to_str() {
        Some(s) if s.eq_ignore_ascii_case(COMPUTER) => Mode::Computer,
        Some(s) if s.eq_ignore_ascii_case(TRASH) => Mode::Trash,
        _ => Mode::Folder,
    }
}

pub fn is_place(p: &Path) -> bool {
    !matches!(mode_for(p), Mode::Folder)
}

/// Lo que se escribe en la barra de dirección (o llega de otra app) y significa un lugar.
pub fn parse(s: &str) -> Option<PathBuf> {
    let t = s.trim().trim_end_matches('\\').to_lowercase();
    match t.as_str() {
        "shell:mycomputerfolder" | "este equipo" | "equipo" | "this pc" | "::{20d04fe0-3aea-1069-a2d8-08002b30309d}" | "shell:::{20d04fe0-3aea-1069-a2d8-08002b30309d}" => Some(COMPUTER.into()),
        "shell:recyclebinfolder" | "papelera" | "papelera de reciclaje" | "recycle bin" | "::{645ff040-5081-101b-9f08-00aa002f954e}" | "shell:::{645ff040-5081-101b-9f08-00aa002f954e}" => Some(TRASH.into()),
        _ => None,
    }
}

pub fn title(mode: &Mode) -> Option<&'static str> {
    match mode {
        Mode::Computer => Some("Este equipo"),
        Mode::Trash => Some("Papelera"),
        _ => None,
    }
}

/// Barra de la Papelera, encima de la lista.
const BAR_H: f32 = 34.0;

impl ExplorerApp {
    pub(super) fn load_trash(&mut self, ti: usize) {
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let t = &mut self.tabs[ti];
        // Lo último borrado arriba.
        t.sort = (super::tab::SortCol::Modified, false);
        let (generation, _) = t.begin();
        t.watcher = None;
        let id = t.id;
        spawn("papelera", move || {
            let list = trash::list();
            let _ = tx.send(Msg::TrashList { tab: id, generation, list });
            ctx.request_repaint();
        });
    }

    pub(super) fn trash_listed(&mut self, tab: u64, generation: u64, list: Vec<Trashed>) {
        let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab && t.generation == generation) else { return };
        let items: Vec<Item> = list
            .iter()
            .map(|x| Item {
                entry: Entry {
                    name: x.original.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| x.original.display().to_string()).into(),
                    size: x.size,
                    modified: x.deleted,
                    attrs: if x.is_dir { ATTR_DIRECTORY } else { 0 },
                },
                parent: Some(Arc::from(x.original.parent().unwrap_or(Path::new("")))),
            })
            .collect();
        let n = items.len();
        t.trash = list;
        t.add_batch(items);
        t.finish(Ok(n));
    }

    /// Lo elegido en la Papelera (o todo si no hay nada elegido y `all`).
    fn trash_selection(&self, all: bool) -> Vec<Trashed> {
        let t = self.tab();
        if all {
            return t.trash.clone();
        }
        let mut sel: Vec<u32> = t.selected.iter().copied().collect();
        sel.sort_unstable();
        sel.iter().filter_map(|&i| t.trash.get(i as usize).cloned()).collect()
    }

    /// Las acciones propias de la Papelera. Devuelve true si `a` ya se atendió (o no vale aquí).
    pub(super) fn trash_action(&mut self, a: &Action) -> bool {
        if self.tab().mode != Mode::Trash {
            return false;
        }
        match a {
            Action::TrashRestore => {
                let items = self.trash_selection(false);
                if items.is_empty() {
                    return true;
                }
                let tx = self.tx.clone();
                let n = items.len();
                spawn("restaurar", move || {
                    let r = trash::restore(&items).map(|_| format!("{n} restaurado(s)"));
                    let _ = tx.send(Msg::TrashChanged(r));
                });
                true
            }
            Action::Recycle | Action::AskDelete | Action::TrashEmpty if self.trash_purge.is_some() => {
                self.notify("Espera a que termine de borrar lo anterior", false);
                true
            }
            Action::Recycle | Action::AskDelete => {
                let items = self.trash_selection(false);
                if !items.is_empty() {
                    self.trash_confirm = Some((items, false));
                }
                true
            }
            Action::TrashEmpty => {
                self.trash_confirm = Some((self.trash_selection(true), true));
                true
            }
            Action::OpenSelected => {
                // Abrir algo borrado: se ve con la vista rápida, sin sacarlo de la Papelera.
                self.quicklook = true;
                true
            }
            // Mover o cambiar el nombre dejaría la Papelera de Windows con entradas huérfanas.
            Action::Cut | Action::StartRename | Action::Compress | Action::CompressDialog | Action::ShellMenu(_) | Action::FolderSizes | Action::ToOtherSide(true) => {
                self.notify("En la Papelera solo se puede restaurar, copiar o eliminar", false);
                true
            }
            _ => false,
        }
    }

    pub(super) fn trash_changed(&mut self, r: Result<String, String>) {
        self.purge_tick();
        self.trash_purge = None;
        match r {
            Ok(m) => self.notify(m, false),
            Err(e) => self.notify(e, true),
        }
        for i in 0..self.tabs.len() {
            if self.tabs[i].mode == Mode::Trash {
                self.load(i);
            }
        }
    }

    /// La barra de la Papelera y, debajo, la lista de siempre.
    pub(super) fn trash_bar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) -> Rect {
        let full = ui.max_rect();
        let bar = Rect::from_min_size(full.min, vec2(full.width(), BAR_H));
        let pal = self.pal.clone();
        ui.painter().rect_filled(bar, 0.0, pal.toolbar);
        ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, pal.sep));
        let t = self.tab();
        // Sin contar lo que ya se borró y aún no se ha vuelto a listar.
        let n = t.trash.len() - t.gone.len().min(t.trash.len());
        let total: u64 = t.trash.iter().enumerate().filter(|(i, _)| !t.gone.contains(&(*i as u32))).map(|(_, x)| x.size).sum();
        let sel = t.selected.len();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(12.0, 4.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.label(RichText::new("Papelera").font(semibold(12.0)).color(pal.text));
        let what = if n == 0 { "· vacía".to_string() } else { format!("· {n} elementos, {}", size_human(total)) };
        child.label(RichText::new(what).font(body(12.0)).color(pal.text2));
        if let Some(run) = &self.trash_purge {
            // Borrando: el progreso en lugar de los botones.
            let p = run.p.clone();
            let (total, bytes, all) = (run.total, run.bytes, run.all);
            let secs = run.started.elapsed().as_secs_f32();
            child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let cancelling = p.cancel.load(std::sync::atomic::Ordering::Relaxed);
                if ui.add_enabled(!cancelling, egui::Button::new(if cancelling { "Cancelando…" } else { "Cancelar" })).clicked() {
                    p.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                let done = p.done.load(std::sync::atomic::Ordering::Relaxed);
                let files = p.files.load(std::sync::atomic::Ordering::Relaxed);
                let gone_bytes = p.bytes.load(std::sync::atomic::Ordering::Relaxed).min(bytes);
                let frac = if bytes > 0 { gone_bytes as f32 / bytes as f32 } else { done as f32 / total.max(1) as f32 };
                let rate = if secs > 0.5 { files as f32 / secs } else { 0.0 };
                let left = if frac > 0.02 && secs > 1.0 { Some(secs / frac - secs) } else { None };
                let mut info = format!("{} de {total} · {} restantes", done, size_human(bytes - gone_bytes));
                if rate > 0.0 {
                    info.push_str(&format!(" · {:.0} archivos/s", rate));
                }
                if let Some(l) = left {
                    info.push_str(&if l < 60.0 { format!(" · ~{:.0} s", l.max(1.0)) } else { format!(" · ~{:.0} min", l / 60.0) });
                }
                ui.add(egui::ProgressBar::new(frac.clamp(0.0, 1.0)).desired_width(180.0).desired_height(8.0).corner_radius(4.0));
                ui.label(RichText::new(info).font(body(11.5)).color(pal.text2));
                let cur = p.current.lock().map(|c| c.clone()).unwrap_or_default();
                let what = if all { "Vaciando" } else { "Eliminando" };
                ui.label(RichText::new(format!("{what}: {cur}")).font(body(11.5)).color(pal.text));
            });
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            return Rect::from_min_max(pos2(full.left(), bar.bottom()), full.max);
        }
        child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(n > 0, egui::Button::new("Vaciar la Papelera")).clicked() {
                actions.push(Action::TrashEmpty);
            }
            if ui.add_enabled(sel > 0, egui::Button::new("Eliminar")).on_hover_text("Supr").clicked() {
                actions.push(Action::AskDelete);
            }
            if ui.add_enabled(sel > 0, egui::Button::new("Restaurar")).on_hover_text("Devuelve lo elegido a donde estaba").clicked() {
                actions.push(Action::TrashRestore);
            }
        });
        Rect::from_min_max(pos2(full.left(), bar.bottom()), full.max)
    }

    /// Quita de la lista lo que ya se borró (se llama en cada fotograma mientras se borra).
    pub(super) fn purge_tick(&mut self) {
        let Some(run) = &self.trash_purge else { return };
        let gone: std::collections::HashSet<PathBuf> = std::mem::take(&mut *run.p.gone.lock().unwrap()).into_iter().collect();
        if gone.is_empty() {
            return;
        }
        for t in self.tabs.iter_mut().filter(|t| t.mode == Mode::Trash) {
            let idx: Vec<u32> = t.trash.iter().enumerate().filter(|(_, x)| gone.contains(&x.data)).map(|(i, _)| i as u32).collect();
            if idx.is_empty() {
                continue;
            }
            t.gone.extend(idx);
            t.apply_filter();
        }
    }

    pub(super) fn trash_dialog(&mut self, ctx: &egui::Context) {
        let Some((items, all)) = self.trash_confirm.clone() else { return };
        let pal = self.pal.clone();
        let mut decided: Option<bool> = None;
        alert(ctx, "papelera", |ui| {
            alert_icon(ui, &pal);
            let q = if all {
                "¿Vaciar la Papelera?".to_string()
            } else if items.len() == 1 {
                format!("¿Eliminar «{}» para siempre?", items[0].original.file_name().unwrap_or_default().to_string_lossy())
            } else {
                format!("¿Eliminar estos {} elementos para siempre?", items.len())
            };
            ui.label(RichText::new(q).font(semibold(13.0)).color(pal.text));
            ui.add_space(4.0);
            ui.label(RichText::new("No se podrá deshacer.").font(body(11.5)).color(pal.text2));
            ui.add_space(14.0);
            ui.columns(2, |c| {
                if wide_button(&mut c[0], &pal, "Cancelar", false).clicked() || c[0].input(|i| i.key_pressed(Key::Escape)) {
                    decided = Some(false);
                }
                if wide_button(&mut c[1], &pal, if all { "Vaciar" } else { "Eliminar" }, true).clicked() || c[1].input(|i| i.key_pressed(Key::Enter)) {
                    decided = Some(true);
                }
            });
        });
        if decided == Some(true) && self.trash_purge.is_none() {
            let tx = self.tx.clone();
            let p = Arc::new(trash::Purge::default());
            self.trash_purge = Some(PurgeRun { p: p.clone(), total: items.len(), bytes: items.iter().map(|t| t.size).sum(), all, started: std::time::Instant::now() });
            let ctx = self.ctx.clone();
            spawn("vaciar papelera", move || {
                // Uno a uno, contando: la lista se va vaciando y se ve cuánto falta.
                let r = trash::purge_with(&items, &p);
                let cancelled = p.cancel.load(std::sync::atomic::Ordering::Relaxed);
                // Vaciar entera: lo que quede (de otros programas, fichas sueltas) con el motor de Windows.
                if all && !cancelled && r.is_ok() {
                    let _ = trash::empty_all();
                }
                let r = r.map(|n| match (all, cancelled) {
                    (_, true) => format!("Cancelado: {n} de {} eliminado(s)", items.len()),
                    (true, false) => "Papelera vaciada".to_string(),
                    (false, false) => format!("{n} eliminado(s)"),
                });
                let _ = tx.send(Msg::TrashChanged(r));
                ctx.request_repaint();
            });
        }
        if decided.is_some() {
            self.trash_confirm = None;
        }
    }

    /// «Este equipo»: las unidades con su espacio y las carpetas del usuario.
    pub(super) fn computer_view(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, pal.bg);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(24.0, 18.0))).layout(egui::Layout::top_down(egui::Align::Min)));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut child, |ui| {
            let heading = |ui: &mut Ui, s: &str| {
                ui.add_space(6.0);
                ui.label(RichText::new(s).font(semibold(13.0)).color(pal.text2));
                ui.add_space(6.0);
            };
            heading(ui, "Unidades");
            let w = 270.0;
            let cols = ((ui.available_width() + 12.0) / (w + 12.0)).floor().max(1.0) as usize;
            let drives = self.drives.clone();
            for row in drives.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for d in row {
                        let (r, resp) = ui.allocate_exact_size(vec2(w, 66.0), Sense::click());
                        let p = ui.painter();
                        p.rect_filled(r, 10.0, if resp.hovered() { pal.sidebar_sel } else { pal.field });
                        let glyph = match d.kind {
                            DriveKind::Removable => '\u{E88E}',
                            DriveKind::Network => '\u{E8CE}',
                            DriveKind::Optical => '\u{E958}',
                            _ => '\u{EDA2}',
                        };
                        p.text(pos2(r.left() + 30.0, r.center().y), egui::Align2::CENTER_CENTER, glyph, glyph_font(26.0), pal.accent);
                        let x = r.left() + 56.0;
                        let tw = r.right() - 14.0 - x;
                        let g = galley_trunc(p, &d.display_name(), semibold(12.5), pal.text, tw);
                        p.galley(pos2(x, r.top() + 10.0), g, pal.text);
                        if d.total > 0 {
                            let frac = d.used_fraction();
                            let bar = Rect::from_min_size(pos2(x, r.top() + 31.0), vec2(tw, 6.0));
                            p.rect_filled(bar, 3.0, pal.sep);
                            let fill = Rect::from_min_size(bar.min, vec2(tw * frac.clamp(0.02, 1.0), 6.0));
                            p.rect_filled(fill, 3.0, if frac > 0.9 { pal.red } else { pal.accent });
                            let g = galley_trunc(p, &format!("{} libres de {}", size_human(d.free), size_human(d.total)), body(11.0), pal.text2, tw);
                            p.galley(pos2(x, r.top() + 42.0), g, pal.text2);
                        }
                        if resp.clicked() || resp.double_clicked() {
                            actions.push(Action::Navigate(d.root.clone()));
                        }
                        if resp.middle_clicked() {
                            actions.push(Action::NewTabAt(d.root.clone()));
                        }
                        resp.context_menu(|ui| {
                            if ui.button("Abrir en una pestaña nueva").clicked() {
                                actions.push(Action::NewTabAt(d.root.clone()));
                                ui.close();
                            }
                            if ui.button("Uso del disco").clicked() {
                                actions.push(Action::DiskMap(d.root.clone()));
                                ui.close();
                            }
                            if ui.button("Propiedades").clicked() {
                                actions.push(Action::Properties(d.root.clone()));
                                ui.close();
                            }
                        });
                    }
                });
                ui.add_space(12.0);
            }
            heading(ui, "Carpetas");
            let mut places: Vec<(String, PathBuf, char)> = self.known.iter().map(|(n, p)| (n.to_string(), p.clone(), '\u{E8B7}')).collect();
            places.push(("Papelera".into(), TRASH.into(), '\u{E74D}'));
            let w = 170.0;
            let cols = ((ui.available_width() + 12.0) / (w + 12.0)).floor().max(1.0) as usize;
            for row in places.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for (name, path, glyph) in row {
                        let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
                        let p = ui.painter();
                        if resp.hovered() {
                            p.rect_filled(r, 8.0, pal.sidebar_sel);
                        }
                        p.text(pos2(r.left() + 20.0, r.center().y), egui::Align2::CENTER_CENTER, *glyph, glyph_font(17.0), pal.accent);
                        let g = galley_trunc(p, name, body(12.5), pal.text, w - 44.0);
                        p.galley(pos2(r.left() + 38.0, r.center().y - g.size().y / 2.0), g, pal.text);
                        if resp.clicked() {
                            actions.push(Action::Navigate(path.clone()));
                        }
                        if resp.middle_clicked() {
                            actions.push(Action::NewTabAt(path.clone()));
                        }
                    }
                });
                ui.add_space(6.0);
            }
        });
    }
}
