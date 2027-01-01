//! El estante: una bandeja donde se van dejando archivos de carpetas distintas para luego
//! soltarlos todos juntos en otra (copiar o mover aquí, o arrastrarlos a cualquier programa).
//! Se llena arrastrando encima (aparece solo al arrastrar archivos), con «Añadir al estante» o
//! con Ctrl+Mayús+E. Se guarda al cerrar.

use std::path::{Path, PathBuf};

use egui::{self, Align2, Color32, Id, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

use super::ui::{body, glyph_font, mac_button, semibold};
use super::{Action, ExplorerApp};
use crate::win::icons::IconKey;

#[derive(Default)]
pub struct Shelf {
    pub items: Vec<PathBuf>,
    pub open: bool,
    /// Dónde se dibujó el último fotograma (para saber si se soltó algo encima).
    pub rect: Option<Rect>,
}

impl Shelf {
    /// Añade sin repetir. Devuelve cuántos eran nuevos.
    pub fn add(&mut self, paths: impl IntoIterator<Item = PathBuf>) -> usize {
        let mut n = 0;
        for p in paths {
            if !self.items.iter().any(|q| q.as_os_str().eq_ignore_ascii_case(p.as_os_str())) {
                self.items.push(p);
                n += 1;
            }
        }
        n
    }

    /// Quita lo que ya no existe (movido, borrado).
    pub fn prune(&mut self) {
        self.items.retain(|p| p.exists());
    }
}

fn shelf_file() -> PathBuf {
    crate::settings::config_dir().join("estante.json")
}

pub fn load() -> Vec<PathBuf> {
    std::fs::read(shelf_file()).ok().and_then(|b| serde_json::from_slice::<Vec<PathBuf>>(&b).ok()).unwrap_or_default().into_iter().filter(|p| p.exists()).collect()
}

pub fn save(items: &[PathBuf]) {
    if let Ok(s) = serde_json::to_vec_pretty(items) {
        let _ = std::fs::create_dir_all(crate::settings::config_dir());
        let _ = std::fs::write(shelf_file(), s);
    }
}

impl ExplorerApp {
    /// ¿Se soltó encima del estante? Entonces se queda ahí.
    pub(super) fn drop_on_shelf(&mut self, files: &[PathBuf]) -> bool {
        let (Some(r), Some(pos)) = (self.shelf.rect, self.cursor_in_window()) else { return false };
        if !r.contains(pos) {
            return false;
        }
        let files: Vec<PathBuf> = files.iter().filter(|p| !crate::archive::is_inside(p)).cloned().collect();
        let n = self.shelf.add(files);
        self.shelf.open = true;
        save(&self.shelf.items);
        self.notify(if n == 0 { "Ya estaba en el estante".into() } else { format!("{n} elemento(s) en el estante") }, false);
        true
    }

    pub(super) fn shelf_add(&mut self, paths: Vec<PathBuf>) {
        let paths = if paths.is_empty() { self.tab().selected_paths() } else { paths };
        let inside = paths.iter().any(|p| crate::archive::is_inside(p));
        let paths: Vec<PathBuf> = paths.into_iter().filter(|p| p.exists()).collect();
        if paths.is_empty() {
            self.notify(if inside { "Lo de dentro de un comprimido no puede ir al estante: extráelo antes" } else { "Elige lo que quieras dejar en el estante" }, false);
            return;
        }
        let n = self.shelf.add(paths);
        self.shelf.open = true;
        save(&self.shelf.items);
        self.notify(format!("{n} elemento(s) añadidos al estante · {} en total", self.shelf.items.len()), false);
    }

    /// Copia (o mueve) todo lo del estante a la carpeta actual. Al moverse, sale del estante.
    pub(super) fn shelf_drop(&mut self, mv: bool) {
        let here = self.tab().path.clone();
        self.shelf.prune();
        if self.shelf.items.is_empty() {
            return;
        }
        if self.tab().is_search() || !(here.is_dir() || crate::archive::split(&here).is_some()) {
            self.notify("Abre la carpeta donde quieras dejarlos", false);
            return;
        }
        let items: Vec<PathBuf> = self.shelf.items.iter().filter(|p| p.parent() != Some(here.as_path()) && !here.starts_with(p)).cloned().collect();
        if items.is_empty() {
            self.notify("Ya están en esta carpeta", false);
            return;
        }
        if self.add_to_archive(items.clone(), &here) {
            if mv {
                self.notify("En un comprimido se copian (los originales siguen en su sitio)", false);
            }
            return;
        }
        self.ops.push(if mv { crate::ops::Kind::Move } else { crate::ops::Kind::Copy }, items.clone(), here);
        self.ops_open = true;
        if mv {
            self.shelf.items.retain(|p| !items.contains(p));
            save(&self.shelf.items);
        }
    }

    pub(super) fn shelf_panel(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        // Arrastrando archivos por la ventana: aparece para poder soltarlos encima.
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty()) || self.in_drag.is_some();
        if !self.shelf.open && !hovering {
            self.shelf.rect = None;
            return;
        }
        let pal = self.pal.clone();
        let screen = ctx.content_rect();
        let w = 300.0;
        let mut close = false;
        let mut remove: Option<usize> = None;
        let mut drag: Option<Vec<PathBuf>> = None;
        let items = self.shelf.items.clone();
        let r = egui::Area::new(Id::unique("estante"))
            .order(egui::Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -40.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(pal.preview_bg)
                    .stroke(Stroke::new(if hovering { 2.0 } else { 1.0 }, if hovering { pal.accent } else { pal.sep }))
                    .corner_radius(10)
                    .inner_margin(10.0)
                    .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_black_alpha(if pal.dark { 120 } else { 45 }) })
                    .show(ui, |ui| {
                        ui.set_width(w);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("\u{E7B8}").font(glyph_font(15.0)).color(pal.accent));
                            ui.label(RichText::new("Estante").font(semibold(13.0)).color(pal.text));
                            if !items.is_empty() {
                                ui.label(RichText::new(format!("· {}", items.len())).font(body(12.0)).color(pal.text3));
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(RichText::new("\u{E711}").font(glyph_font(11.0))).frame(false)).on_hover_text("Esconder (lo que hay se queda)").clicked() {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(6.0);
                        if items.is_empty() || hovering {
                            let (rect, _) = ui.allocate_exact_size(vec2(w, if items.is_empty() { 74.0 } else { 44.0 }), Sense::hover());
                            ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.2, if hovering { pal.accent } else { pal.sep }), egui::StrokeKind::Inside);
                            let msg = if hovering { "Suelta aquí para dejarlo en el estante" } else { "Arrastra aquí archivos de cualquier carpeta\no usa «Añadir al estante» (Ctrl+Mayús+E)" };
                            ui.painter().text(rect.center(), Align2::CENTER_CENTER, msg, body(11.5), if hovering { pal.accent } else { pal.text3 });
                        }
                        if !items.is_empty() {
                            let h = (items.len() as f32 * 30.0).min(210.0);
                            egui::ScrollArea::vertical().max_height(h).auto_shrink([false, true]).show(ui, |ui| {
                                for (k, p) in items.iter().enumerate() {
                                    if let Some(d) = self.shelf_row(ui, p, w, &mut remove, k) {
                                        drag = Some(d);
                                    }
                                }
                            });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                let (rect, grip) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click_and_drag());
                                ui.painter().text(rect.center(), Align2::CENTER_CENTER, "\u{E76F}", glyph_font(15.0), if grip.hovered() { pal.accent } else { pal.text2 });
                                let grip = grip.on_hover_text("Arrastra desde aquí para llevarlo todo a otra carpeta o programa").on_hover_cursor(egui::CursorIcon::Grab);
                                if grip.drag_started() {
                                    drag = Some(items.clone());
                                }
                                if mac_button(ui, &pal, "Copiar aquí", true).on_hover_text("Copia todo a la carpeta que estás viendo").clicked() {
                                    actions.push(Action::ShelfDrop(false));
                                }
                                if mac_button(ui, &pal, "Mover aquí", false).on_hover_text("Mueve todo a la carpeta que estás viendo y lo quita del estante").clicked() {
                                    actions.push(Action::ShelfDrop(true));
                                }
                                if mac_button(ui, &pal, "Vaciar", false).on_hover_text("Solo vacía el estante; los archivos no se tocan").clicked() {
                                    actions.push(Action::ShelfClear);
                                }
                            });
                        }
                    });
            });
        self.shelf.rect = Some(r.response.rect.intersect(screen));
        if let Some(k) = remove {
            self.shelf.items.remove(k);
            save(&self.shelf.items);
        }
        if close {
            self.shelf.open = false;
        }
        if let Some(paths) = drag {
            // Bloquea hasta soltar (como arrastrar desde la lista).
            crate::win::shellmenu::drag_out_any(&paths);
            self.shelf.prune();
            save(&self.shelf.items);
        }
    }

    /// Una fila: icono, nombre y carpeta. Devuelve lo que hay que arrastrar si se empezó a
    /// arrastrar la fila.
    fn shelf_row(&mut self, ui: &mut Ui, p: &Path, w: f32, remove: &mut Option<usize>, k: usize) -> Option<Vec<PathBuf>> {
        let pal = self.pal.clone();
        let (rect, r) = ui.allocate_exact_size(vec2(w - 8.0, 28.0), Sense::click_and_drag());
        if r.hovered() {
            ui.painter().rect_filled(rect, 6.0, pal.control_hover);
        }
        let key = if p.is_dir() { IconKey::Folder } else { IconKey::Ext(p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()) };
        if let Some(tex) = self.icon(&key) {
            ui.painter().image(tex, Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(18.0, 18.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string());
        let folder = p.parent().map(|f| f.display().to_string()).unwrap_or_default();
        let text_w = rect.width() - 60.0;
        let galley = ui.painter().layout(name, body(12.0), pal.text, text_w);
        ui.painter().galley(pos2(rect.left() + 30.0, rect.top() + 2.0), galley, pal.text);
        let g2 = ui.painter().layout(folder.clone(), body(10.0), pal.text3, text_w);
        ui.painter().with_clip_rect(Rect::from_min_size(pos2(rect.left() + 30.0, rect.top() + 15.0), vec2(text_w, 13.0))).galley(pos2(rect.left() + 30.0, rect.top() + 15.0), g2, pal.text3);
        let x = Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), vec2(20.0, 20.0));
        let xr = ui.interact(x, Id::unique(("estante-quitar", k)), Sense::click());
        if r.hovered() || xr.hovered() {
            ui.painter().text(x.center(), Align2::CENTER_CENTER, "\u{E711}", glyph_font(10.0), if xr.hovered() { pal.red } else { pal.text3 });
        }
        if xr.on_hover_text("Quitar del estante").clicked() {
            *remove = Some(k);
        }
        let r = r.on_hover_text(p.display().to_string());
        if r.double_clicked() {
            let _ = crate::win::shell::open(p);
        }
        r.drag_started().then(|| vec![p.to_path_buf()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_without_repeats() {
        let mut s = Shelf::default();
        assert_eq!(s.add([PathBuf::from(r"C:\a\x.txt"), PathBuf::from(r"C:\b\y.txt")]), 2);
        assert_eq!(s.add([PathBuf::from(r"c:\A\X.TXT"), PathBuf::from(r"C:\c")]), 1);
        assert_eq!(s.items.len(), 3);
    }
}
