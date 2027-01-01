//! Hojas pequeñas: «Comprimir…» (ZIP o 7z, con contraseña) y la petición de contraseña de un
//! comprimido cifrado, que al aceptarse repite lo que se estaba haciendo.

use std::path::{Path, PathBuf};

use egui::{self, Align2, RichText, vec2};

use super::ui::{body, mac_button, semibold};
use super::{Action, ExplorerApp, Msg, spawn};
use super::undo::UndoOp;
use crate::archive::{self, Pack};

pub struct PackDlg {
    pub sources: Vec<PathBuf>,
    pub name: String,
    pub seven: bool,
    pub password: String,
    pub confirm: String,
    pub first: bool,
}

pub struct PwPrompt {
    pub archive: PathBuf,
    pub retry: Action,
    pub text: String,
    pub wrong: bool,
    pub first: bool,
}

impl ExplorerApp {
    /// Abre «Comprimir…» con lo seleccionado (todo de la misma carpeta).
    pub(super) fn pack_dialog(&mut self) {
        let sources = self.tab().selected_paths();
        let parent = sources.first().and_then(|p| p.parent()).map(Path::to_path_buf);
        let sources: Vec<PathBuf> = sources.into_iter().filter(|p| p.parent().map(Path::to_path_buf) == parent).collect();
        let Some(zip) = archive::zip_name_for(&sources) else {
            self.notify("Selecciona lo que quieras comprimir", false);
            return;
        };
        let name = zip.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        self.pack = Some(PackDlg { sources, name, seven: false, password: String::new(), confirm: String::new(), first: true });
    }

    /// Lo que hace falta cuando una operación falla por contraseña: pedirla.
    pub(super) fn ask_password(&mut self, archive: PathBuf, retry: Action, wrong: bool) {
        self.pw = Some(PwPrompt { archive, retry, text: String::new(), wrong, first: true });
    }

    pub(super) fn sheets(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        self.pack_sheet(ctx);
        self.sync_sheet(ctx);
        self.password_sheet(ctx, actions);
    }

    fn pack_sheet(&mut self, ctx: &egui::Context) {
        let Some(d) = self.pack.as_mut() else { return };
        let pal = self.pal.clone();
        let (mut go, mut close) = (false, false);
        egui::Window::new("Comprimir")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
            .show(ctx, |ui| {
                ui.set_width(380.0);
                let what = if d.sources.len() == 1 {
                    format!("«{}»", d.sources[0].file_name().unwrap_or_default().to_string_lossy())
                } else {
                    format!("{} elementos", d.sources.len())
                };
                ui.label(RichText::new(format!("Comprimir {what}")).font(semibold(13.5)).color(pal.text));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Nombre").font(body(12.0)).color(pal.text2));
                    let r = ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(240.0));
                    if d.first {
                        r.request_focus();
                        d.first = false;
                    }
                    ui.label(RichText::new(if d.seven { ".7z" } else { ".zip" }).font(body(12.0)).color(pal.text2));
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Formato").font(body(12.0)).color(pal.text2));
                    ui.selectable_value(&mut d.seven, false, "ZIP").on_hover_text("Lo abre cualquier sistema sin instalar nada");
                    ui.selectable_value(&mut d.seven, true, "7z").on_hover_text("Más pequeño (LZMA2); con contraseña cifra también los nombres");
                });
                ui.add_space(6.0);
                ui.label(RichText::new("Contraseña (opcional, AES-256)").font(body(12.0)).color(pal.text2));
                ui.add(egui::TextEdit::singleline(&mut d.password).password(true).desired_width(f32::INFINITY).hint_text("Sin contraseña"));
                if !d.password.is_empty() {
                    ui.add(egui::TextEdit::singleline(&mut d.confirm).password(true).desired_width(f32::INFINITY).hint_text("Repítela"));
                }
                let mismatch = !d.password.is_empty() && d.password != d.confirm;
                let bad_name = d.name.trim().is_empty() || d.name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']);
                if mismatch && !d.confirm.is_empty() {
                    ui.label(RichText::new("Las contraseñas no coinciden").font(body(11.0)).color(egui::Color32::from_rgb(220, 70, 60)));
                } else if !d.password.is_empty() {
                    ui.label(RichText::new("Si la olvidas no hay forma de recuperar el contenido.").font(body(11.0)).color(pal.text3));
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ok = !mismatch && !bad_name;
                        if ui.add_enabled_ui(ok, |ui| mac_button(ui, &pal, "Comprimir", true)).inner.clicked() {
                            go = true;
                        }
                        if mac_button(ui, &pal, "Cancelar", false).clicked() {
                            close = true;
                        }
                    });
                });
                let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                go |= enter && !mismatch && !bad_name;
                close |= esc;
            });
        if close {
            self.pack = None;
        } else if go {
            let d = self.pack.take().unwrap();
            let Some(dir) = d.sources[0].parent().map(Path::to_path_buf) else { return };
            let zip = archive::free_name(&dir.join(format!("{}.{}", d.name.trim(), if d.seven { "7z" } else { "zip" })));
            let pack = Pack { seven: d.seven, password: (!d.password.is_empty()).then_some(d.password) };
            let tx = self.tx.clone();
            let sources = d.sources;
            self.notify(format!("Comprimiendo {} elemento(s)…", sources.len()), false);
            spawn("comprimir", move || match archive::compress_with(&sources, &zip, &pack, &Default::default()) {
                Ok(()) => {
                    let _ = tx.send(Msg::Info(format!("Creado «{}»", zip.file_name().unwrap_or_default().to_string_lossy())));
                    let _ = tx.send(Msg::Undoable(UndoOp::Compressed { sources, zip, pack }));
                }
                Err(e) => {
                    let _ = tx.send(Msg::OpDone(Err(format!("No se pudo comprimir: {e}"))));
                }
            });
        }
    }

    fn password_sheet(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let Some(p) = self.pw.as_mut() else { return };
        let pal = self.pal.clone();
        let (mut go, mut close) = (false, false);
        egui::Window::new("Contraseña")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("\u{E72E}").font(super::ui::glyph_font(26.0)).color(pal.text2));
                    ui.vertical(|ui| {
                        let name = p.archive.file_name().unwrap_or_default().to_string_lossy().into_owned();
                        if archive::is_vault(&p.archive) {
                            let name = p.archive.file_stem().unwrap_or_default().to_string_lossy();
                            ui.label(RichText::new(format!("Bóveda «{name}»")).font(semibold(13.5)).color(pal.text));
                            ui.label(RichText::new("Escribe la contraseña para abrirla. Se cierra sola al esconder el explorador, o con «Cerrar bóveda».").font(body(11.5)).color(pal.text2));
                        } else {
                            ui.label(RichText::new(format!("«{name}» está protegido")).font(semibold(13.5)).color(pal.text));
                            ui.label(RichText::new("Escribe la contraseña para abrirlo. Solo se recuerda mientras el explorador esté abierto.").font(body(11.5)).color(pal.text2));
                        }
                    });
                });
                ui.add_space(10.0);
                let r = ui.add(egui::TextEdit::singleline(&mut p.text).password(true).desired_width(f32::INFINITY).hint_text("Contraseña"));
                if p.first {
                    r.request_focus();
                    p.first = false;
                }
                if p.wrong {
                    ui.label(RichText::new("La contraseña no es correcta").font(body(11.0)).color(egui::Color32::from_rgb(220, 70, 60)));
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mac_button(ui, &pal, "Abrir", true).clicked() {
                            go = true;
                        }
                        if mac_button(ui, &pal, "Cancelar", false).clicked() {
                            close = true;
                        }
                    });
                });
                let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                go |= enter && !p.text.is_empty();
                close |= esc;
            });
        if close {
            self.pw = None;
        } else if go && !self.pw.as_ref().unwrap().text.is_empty() {
            let p = self.pw.take().unwrap();
            archive::set_password(&p.archive, &p.text);
            actions.push(p.retry);
        }
    }
}
