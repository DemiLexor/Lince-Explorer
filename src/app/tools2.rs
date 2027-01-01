//! Las ventanas de las reglas automáticas, las versiones anteriores de un archivo y la bóveda
//! cifrada (crearla y cerrarla). La lógica está en `crate::rules`, `crate::win::versions` y
//! `crate::archive`.

use std::path::{Path, PathBuf};

use egui::{self, Align2, Color32, RichText, vec2};

use super::ui::{body, glyph_font, mac_button, semibold};
use super::{ExplorerApp, Msg, spawn};
use crate::rules::Rule;
use crate::win::versions::Version;

pub struct RulesDlg {
    pub rules: Vec<Rule>,
    pub running: bool,
}

pub struct VersionsDlg {
    pub file: PathBuf,
    /// `None` mientras se buscan.
    pub list: Option<Vec<Version>>,
    /// Hay alguna fuente de versiones en el equipo (si no, se explica cómo activarla).
    pub any_source: bool,
    pub busy: bool,
}

pub struct NewVault {
    pub dir: PathBuf,
    pub name: String,
    pub password: String,
    pub confirm: String,
    /// Lo seleccionado al abrirla, que se puede copiar dentro.
    pub sel: Vec<PathBuf>,
    pub with_sel: bool,
    pub first: bool,
}

/// Tipos de archivo de un clic para las reglas.
const PRESETS: &[(&str, &str)] = &[
    ("PDF", "pdf"),
    ("Imágenes", "jpg, jpeg, png, gif, webp, heic, bmp, svg"),
    ("Vídeos", "mp4, mov, mkv, avi, webm"),
    ("Música", "mp3, wav, flac, m4a, ogg"),
    ("Documentos", "doc, docx, xls, xlsx, ppt, pptx, txt, odt, csv"),
    ("Comprimidos", "zip, rar, 7z, tar, gz"),
    ("Instaladores", "exe, msi"),
    ("3D", "stl, 3mf, obj, fbx, glb, gltf, blend"),
];

fn red() -> Color32 {
    Color32::from_rgb(220, 70, 60)
}

fn when_text(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map(|t| t.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default()
}

impl ExplorerApp {
    // --- Reglas automáticas ---

    /// Vuelve a vigilar con las reglas guardadas (al arrancar y al cambiarlas).
    pub(super) fn restart_rules(&mut self) {
        self.rule_watch = None;
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        self.rule_watch = crate::rules::watch(self.settings.rules.clone(), move |r| {
            let _ = tx.send(Msg::RuleDone(r));
            ctx.request_repaint();
        });
    }

    /// Lo que hizo una regla: se avisa y se puede deshacer (Ctrl+Z).
    pub(super) fn rule_done(&mut self, r: Result<(PathBuf, PathBuf, bool), String>) {
        match r {
            Ok((from, to, copied)) => {
                let name = to.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let dest = to.parent().map(|p| p.display().to_string()).unwrap_or_default();
                self.notify(format!("Regla: «{name}» {} {dest}", if copied { "copiado a" } else { "→" }), false);
                self.undo.push(if copied { super::undo::UndoOp::Copied(vec![(from, to)]) } else { super::undo::UndoOp::Moved(vec![(from, to)]) });
                self.redo.clear();
            }
            Err(e) => self.notify(format!("Una regla no pudo mover un archivo: {e}"), true),
        }
    }

    pub(super) fn open_rules(&mut self) {
        let mut rules = self.settings.rules.clone();
        if rules.is_empty() {
            rules.push(self.new_rule());
        }
        self.rules_dlg = Some(RulesDlg { rules, running: false });
    }

    /// Una regla nueva con lo más habitual: Descargas, PDF → Documentos\PDF.
    fn new_rule(&self) -> Rule {
        let down = dirs::download_dir().unwrap_or_default();
        let docs = dirs::document_dir().unwrap_or_default();
        Rule { folder: down, types: "pdf".into(), dest: docs.join("PDF"), ..Default::default() }
    }

    pub(super) fn rules_window(&mut self, ctx: &egui::Context) {
        let Some(d) = self.rules_dlg.as_mut() else { return };
        let pal = self.pal.clone();
        let here = self.tabs[self.active].path.clone();
        let here_ok = here.is_dir();
        let (mut save, mut close, mut run_now) = (false, false, false);
        let mut remove: Option<usize> = None;
        let mut add = false;
        egui::Window::new("Reglas automáticas")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, -20.0))
            .show(ctx, |ui| {
                ui.set_width(560.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("\u{E945}").font(glyph_font(24.0)).color(pal.accent));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Reglas automáticas").font(semibold(14.5)).color(pal.text));
                        ui.label(RichText::new("Lo que llegue a una carpeta se ordena solo: cuando termina de descargarse o copiarse, va a donde digas. Funcionan mientras el explorador está abierto o en segundo plano, y Ctrl+Z deshace cada movimiento.").font(body(11.5)).color(pal.text2));
                    });
                });
                ui.add_space(8.0);
                egui::ScrollArea::vertical().max_height(360.0).auto_shrink([false, true]).show(ui, |ui| {
                    for (k, r) in d.rules.iter_mut().enumerate() {
                        egui::Frame::new().fill(pal.preview_bg).corner_radius(8).inner_margin(10.0).show(ui, |ui| {
                            ui.set_width(530.0);
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut r.on, RichText::new(format!("Regla {}", k + 1)).font(semibold(12.5)).color(pal.text));
                                ui.label(RichText::new(r.describe()).font(body(11.0)).color(pal.text3));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.add(egui::Button::new(RichText::new("\u{E74D}").font(glyph_font(12.0))).frame(false)).on_hover_text("Borrar la regla").clicked() {
                                        remove = Some(k);
                                    }
                                });
                            });
                            egui::Grid::new(("regla", k)).num_columns(2).spacing(vec2(8.0, 5.0)).show(ui, |ui| {
                                let label = |ui: &mut egui::Ui, s: &str| {
                                    ui.label(RichText::new(s).font(body(12.0)).color(pal.text2));
                                };
                                label(ui, "Cuando llegue a");
                                ui.horizontal(|ui| {
                                    let mut s = r.folder.display().to_string();
                                    if ui.add(egui::TextEdit::singleline(&mut s).desired_width(330.0).hint_text(r"C:\Users\…\Downloads")).changed() {
                                        r.folder = PathBuf::from(super::expand_env(&s));
                                    }
                                    if ui.add_enabled(here_ok, egui::Button::new("Esta carpeta")).on_hover_text(here.display().to_string()).clicked() {
                                        r.folder = here.clone();
                                    }
                                });
                                ui.end_row();
                                label(ui, "Un archivo de tipo");
                                ui.vertical(|ui| {
                                    ui.add(egui::TextEdit::singleline(&mut r.types).desired_width(420.0).hint_text("pdf, docx… (vacío = cualquiera)"));
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                                        for (name, exts) in PRESETS {
                                            if ui.small_button(*name).on_hover_text(*exts).clicked() {
                                                r.types = exts.to_string();
                                            }
                                        }
                                    });
                                });
                                ui.end_row();
                                label(ui, "Cuyo nombre tenga");
                                ui.add(egui::TextEdit::singleline(&mut r.name_has).desired_width(420.0).hint_text("opcional: «factura», «captura»…"));
                                ui.end_row();
                                label(ui, if r.copy { "Copiarlo a" } else { "Moverlo a" });
                                ui.horizontal(|ui| {
                                    let mut s = r.dest.display().to_string();
                                    if ui.add(egui::TextEdit::singleline(&mut s).desired_width(330.0).hint_text(r"Documentos\PDF\{año}")).on_hover_text("Puedes usar {año}, {mes} y {ext}. Una ruta sin unidad va dentro de la carpeta vigilada.").changed() {
                                        r.dest = PathBuf::from(s);
                                    }
                                    if ui.add_enabled(here_ok, egui::Button::new("Esta carpeta")).on_hover_text(here.display().to_string()).clicked() {
                                        r.dest = here.clone();
                                    }
                                });
                                ui.end_row();
                                label(ui, "");
                                ui.checkbox(&mut r.copy, RichText::new("Copiar en vez de mover (el original se queda)").font(body(11.5)).color(pal.text2));
                                ui.end_row();
                            });
                            if r.on && !r.folder.as_os_str().is_empty() && !r.folder.is_dir() {
                                ui.label(RichText::new("No existe la carpeta a vigilar").font(body(11.0)).color(red()));
                            } else if r.on && r.dest.as_os_str().is_empty() {
                                ui.label(RichText::new("Falta a dónde llevarlo").font(body(11.0)).color(red()));
                            }
                        });
                        ui.add_space(6.0);
                    }
                });
                ui.add_space(4.0);
                if ui.button("+ Añadir una regla").clicked() {
                    add = true;
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!d.running, egui::Button::new(if d.running { "Ordenando…" } else { "Ordenar ahora lo que ya hay" })).on_hover_text("Aplica las reglas (ya guardadas) a los archivos que ya están en sus carpetas").clicked() {
                        run_now = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mac_button(ui, &pal, "Guardar", true).clicked() {
                            save = true;
                        }
                        if mac_button(ui, &pal, "Cancelar", false).clicked() {
                            close = true;
                        }
                    });
                });
                close |= ui.input(|i| i.key_pressed(egui::Key::Escape));
            });
        if let Some(k) = remove {
            d.rules.remove(k);
        }
        if add {
            let r = self.new_rule();
            self.rules_dlg.as_mut().unwrap().rules.push(r);
        }
        if run_now {
            let d = self.rules_dlg.as_mut().unwrap();
            d.running = true;
            // Se guardan antes: lo que se aplica es lo que se ve.
            self.settings.rules = d.rules.clone();
            self.settings.save();
            self.restart_rules();
            let rules = self.settings.rules.clone();
            let tx = self.tx.clone();
            spawn("ordenar", move || {
                let res = crate::rules::apply_existing(&rules);
                let _ = tx.send(Msg::RulesApplied(res));
            });
        }
        if save {
            let d = self.rules_dlg.take().unwrap();
            self.settings.rules = d.rules;
            self.settings.save();
            self.restart_rules();
            let n = self.settings.rules.iter().filter(|r| r.on && r.valid()).count();
            self.notify(if n == 0 { "Sin reglas activas".into() } else { format!("{n} regla(s) activas") }, false);
        } else if close {
            self.rules_dlg = None;
        }
    }

    pub(super) fn rules_applied(&mut self, res: Vec<Result<(PathBuf, PathBuf, bool), String>>) {
        if let Some(d) = self.rules_dlg.as_mut() {
            d.running = false;
        }
        let mut moved = Vec::new();
        let mut copied = Vec::new();
        let mut errors = 0;
        for r in res {
            match r {
                Ok((a, b, true)) => copied.push((a, b)),
                Ok((a, b, false)) => moved.push((a, b)),
                Err(_) => errors += 1,
            }
        }
        let n = moved.len() + copied.len();
        if !moved.is_empty() {
            self.undo.push(super::undo::UndoOp::Moved(moved));
        }
        if !copied.is_empty() {
            self.undo.push(super::undo::UndoOp::Copied(copied));
        }
        let err = if errors > 0 { format!(" · {errors} no se pudieron") } else { String::new() };
        self.notify(if n == 0 { format!("No había nada que ordenar{err}") } else { format!("{n} archivo(s) ordenados · Ctrl+Z lo deshace{err}") }, errors > 0);
    }

    // --- Versiones anteriores ---

    pub(super) fn open_versions(&mut self, file: PathBuf) {
        if !file.is_file() {
            self.notify("Las versiones anteriores son de archivos (no de carpetas ni de lo de dentro de un comprimido)", false);
            return;
        }
        self.versions = Some(VersionsDlg { file: file.clone(), list: None, any_source: true, busy: false });
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        spawn("versiones", move || {
            let list = crate::win::versions::list(&file);
            let any = !list.is_empty() || crate::win::versions::any_source();
            let _ = tx.send(Msg::Versions(file, list, any));
            ctx.request_repaint();
        });
    }

    pub(super) fn versions_window(&mut self, ctx: &egui::Context) {
        let Some(d) = self.versions.as_mut() else { return };
        let pal = self.pal.clone();
        let mut close = false;
        let mut act: Option<(usize, u8)> = None;
        let mut open_fh = false;
        egui::Window::new("Versiones anteriores")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, -30.0))
            .show(ctx, |ui| {
                ui.set_width(520.0);
                let name = d.file.file_name().unwrap_or_default().to_string_lossy().into_owned();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("\u{E81C}").font(glyph_font(24.0)).color(pal.accent));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("Versiones anteriores de «{name}»")).font(semibold(14.0)).color(pal.text));
                        ui.label(RichText::new("Las copias que guarda Windows: el Historial de archivos y las instantáneas (puntos de restauración, copias de seguridad).").font(body(11.5)).color(pal.text2));
                    });
                });
                ui.add_space(10.0);
                match &d.list {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new("Buscando copias…").font(body(12.0)).color(pal.text2));
                        });
                    }
                    Some(list) if list.is_empty() => {
                        egui::Frame::new().fill(pal.preview_bg).corner_radius(8).inner_margin(12.0).show(ui, |ui| {
                            ui.set_width(490.0);
                            if d.any_source {
                                ui.label(RichText::new("No hay versiones anteriores de este archivo: no ha cambiado desde la última copia, o es más nuevo que ella.").font(body(12.0)).color(pal.text2));
                            } else {
                                ui.label(RichText::new("Windows no está guardando copias en este equipo.").font(semibold(12.5)).color(pal.text));
                                ui.add_space(4.0);
                                ui.label(RichText::new("Para tener versiones de tus archivos, activa el Historial de archivos con un disco externo o una carpeta de red. Desde entonces guarda cada hora lo que cambie en tus carpetas (Documentos, Imágenes, Escritorio…).").font(body(12.0)).color(pal.text2));
                                ui.add_space(8.0);
                                if mac_button(ui, &pal, "Abrir el Historial de archivos", true).clicked() {
                                    open_fh = true;
                                }
                            }
                        });
                    }
                    Some(list) => {
                        let cur = std::fs::metadata(&d.file).ok();
                        if let Some(m) = &cur {
                            let t = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64);
                            ui.label(RichText::new(format!("Ahora: {} · {}", when_text(t), crate::core::format::size_human(m.len()))).font(body(11.5)).color(pal.text3));
                            ui.add_space(4.0);
                        }
                        egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                            for (k, v) in list.iter().enumerate() {
                                egui::Frame::new().fill(pal.preview_bg).corner_radius(6).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                                    ui.set_width(490.0);
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(when_text(v.when_ms)).font(semibold(12.5)).color(pal.text));
                                            ui.label(RichText::new(format!("{} · {}", crate::core::format::size_human(v.size), v.source.label())).font(body(11.0)).color(pal.text3));
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.add_enabled_ui(!d.busy, |ui| {
                                                if ui.button("Restaurar").on_hover_text("Pone esta versión en lugar del archivo (el actual va a la Papelera)").clicked() {
                                                    act = Some((k, 2));
                                                }
                                                if ui.button("Guardar copia").on_hover_text("La deja junto al archivo, con la fecha en el nombre").clicked() {
                                                    act = Some((k, 1));
                                                }
                                                if ui.button("Abrir").on_hover_text("Abre una copia de esta versión (sin tocar nada)").clicked() {
                                                    act = Some((k, 0));
                                                }
                                            });
                                        });
                                    });
                                });
                                ui.add_space(4.0);
                            }
                        });
                    }
                }
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mac_button(ui, &pal, "Cerrar", false).clicked() {
                        close = true;
                    }
                });
                close |= ui.input(|i| i.key_pressed(egui::Key::Escape));
            });
        if open_fh {
            let _ = std::process::Command::new("control.exe").args(["/name", "Microsoft.FileHistory"]).spawn();
        }
        if let Some((k, what)) = act {
            let d = self.versions.as_mut().unwrap();
            let Some(v) = d.list.as_ref().and_then(|l| l.get(k)).cloned() else { return };
            let file = d.file.clone();
            d.busy = true;
            let tx = self.tx.clone();
            spawn("versión", move || {
                let r = match what {
                    0 => {
                        // Una copia en el temporal: la del Historial no debe cambiarse por accidente.
                        let dir = crate::archive::temp_root().join(format!("version-{}", v.when_ms));
                        let out = dir.join(file.file_name().unwrap_or_default());
                        std::fs::create_dir_all(&dir)
                            .and_then(|_| std::fs::copy(&v.path, &out))
                            .map_err(|e| e.to_string())
                            .and_then(|_| crate::win::shell::open(&out))
                            .map(|_| String::new())
                    }
                    1 => crate::win::versions::save_copy(&v, &file).map(|p| format!("Guardada como «{}»", p.file_name().unwrap_or_default().to_string_lossy())),
                    _ => crate::win::versions::restore(&v, &file).map(|_| "Versión restaurada · la anterior está en la Papelera".to_string()),
                };
                let _ = tx.send(Msg::VersionDone(r, what == 2));
            });
        }
        if close {
            self.versions = None;
        }
    }

    pub(super) fn version_done(&mut self, r: Result<String, String>, restored: bool) {
        if let Some(d) = self.versions.as_mut() {
            d.busy = false;
        }
        match r {
            Ok(s) if s.is_empty() => {}
            Ok(s) => {
                self.notify(s, false);
                if restored {
                    self.versions = None;
                }
                self.apply(super::Action::Refresh);
            }
            Err(e) => self.notify(e, true),
        }
    }

    // --- Bóveda ---

    pub(super) fn new_vault_dialog(&mut self) {
        let dir = self.tab().path.clone();
        if self.tab().is_search() || !dir.is_dir() {
            self.notify("Abre la carpeta donde quieras crear la bóveda", false);
            return;
        }
        let sel: Vec<PathBuf> = self.tab().selected_paths().into_iter().filter(|p| p.exists()).collect();
        let with_sel = !sel.is_empty();
        self.vault_new = Some(NewVault { dir, name: "Bóveda".into(), password: String::new(), confirm: String::new(), sel, with_sel, first: true });
    }

    pub(super) fn vault_window(&mut self, ctx: &egui::Context) {
        let Some(d) = self.vault_new.as_mut() else { return };
        let pal = self.pal.clone();
        let (mut go, mut close) = (false, false);
        egui::Window::new("Nueva bóveda")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
            .show(ctx, |ui| {
                ui.set_width(400.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("\u{E72E}").font(glyph_font(26.0)).color(pal.accent));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Nueva bóveda cifrada").font(semibold(14.0)).color(pal.text));
                        ui.label(RichText::new("Una carpeta protegida con contraseña: se abre como cualquier otra y, cerrada, su contenido y sus nombres están cifrados (AES-256). Es un archivo 7z, así que también la abre 7-Zip con la contraseña.").font(body(11.5)).color(pal.text2));
                    });
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Nombre").font(body(12.0)).color(pal.text2));
                    let r = ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(250.0));
                    if d.first {
                        r.request_focus();
                        d.first = false;
                    }
                    ui.label(RichText::new(crate::archive::VAULT_EXT).font(body(12.0)).color(pal.text3));
                });
                ui.add_space(6.0);
                ui.add(egui::TextEdit::singleline(&mut d.password).password(true).desired_width(f32::INFINITY).hint_text("Contraseña"));
                ui.add(egui::TextEdit::singleline(&mut d.confirm).password(true).desired_width(f32::INFINITY).hint_text("Repítela"));
                if !d.sel.is_empty() {
                    ui.add_space(4.0);
                    ui.checkbox(&mut d.with_sel, RichText::new(format!("Guardar dentro una copia de lo seleccionado ({})", d.sel.len())).font(body(12.0)).color(pal.text2));
                }
                let mismatch = d.password != d.confirm;
                let short = d.password.chars().count() < 4;
                let bad_name = d.name.trim().is_empty() || d.name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']);
                ui.add_space(4.0);
                if mismatch && !d.confirm.is_empty() {
                    ui.label(RichText::new("Las contraseñas no coinciden").font(body(11.0)).color(red()));
                } else if short && !d.password.is_empty() {
                    ui.label(RichText::new("Usa al menos 4 caracteres (mejor una frase)").font(body(11.0)).color(red()));
                } else {
                    ui.label(RichText::new("Si la olvidas no hay forma de recuperar lo de dentro.").font(body(11.0)).color(pal.text3));
                }
                let ok = !mismatch && !short && !bad_name;
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled_ui(ok, |ui| mac_button(ui, &pal, "Crear", true)).inner.clicked() {
                            go = true;
                        }
                        if mac_button(ui, &pal, "Cancelar", false).clicked() {
                            close = true;
                        }
                    });
                });
                let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                go |= enter && ok;
                close |= esc;
            });
        if close {
            self.vault_new = None;
        } else if go {
            let d = self.vault_new.take().unwrap();
            let dest = crate::archive::free_name(&d.dir.join(format!("{}{}", d.name.trim(), crate::archive::VAULT_EXT)));
            let paths = if d.with_sel { d.sel } else { Vec::new() };
            let tx = self.tx.clone();
            let pw = d.password;
            if !paths.is_empty() {
                self.notify(format!("Creando la bóveda con {} elemento(s)…", paths.len()), false);
            }
            spawn("bóveda", move || {
                let r = crate::archive::create_vault(&dest, &pw, &paths, &Default::default()).map(|_| dest);
                let _ = tx.send(Msg::VaultCreated(r));
            });
        }
    }

    pub(super) fn vault_created(&mut self, r: Result<PathBuf, String>) {
        match r {
            Ok(v) => {
                self.notify(format!("Bóveda «{}» creada y abierta · arrastra dentro lo que quieras proteger", v.file_stem().unwrap_or_default().to_string_lossy()), false);
                self.apply(super::Action::Navigate(v));
            }
            Err(e) => self.notify(format!("No se pudo crear la bóveda: {e}"), true),
        }
    }

    /// Cierra la bóveda: olvida la contraseña, borra lo que se sacó de ella al temporal y las
    /// pestañas que estaban dentro vuelven a la carpeta donde está.
    pub(super) fn lock_vault(&mut self, vault: &Path, quiet: bool) {
        let was = crate::archive::lock(vault);
        let parent = vault.parent().map(Path::to_path_buf).unwrap_or_default();
        for i in 0..self.tabs.len() {
            if self.tabs[i].path.starts_with(vault) {
                self.tabs[i].path = parent.clone();
                self.tabs[i].selected.clear();
                self.load(i);
            }
        }
        self.pv.retain(|_, s| !s.path.starts_with(vault));
        self.icon_cache.retain(|(k, _), _| !matches!(k, crate::win::icons::IconKey::Thumb(p) if p.starts_with(vault)));
        self.quicklook = false;
        if !quiet {
            self.notify(if was { "Bóveda cerrada: para volver a entrar hará falta la contraseña" } else { "La bóveda ya estaba cerrada" }, false);
        }
    }

    /// Todas las bóvedas abiertas (al esconder la ventana o salir).
    pub(super) fn lock_all_vaults(&mut self) {
        for v in crate::archive::unlocked_vaults() {
            self.lock_vault(&v, true);
        }
    }

    /// La bóveda en la que está la pestaña actual, si está en una.
    pub(super) fn current_vault(&self) -> Option<PathBuf> {
        crate::archive::split(&self.tab().path).map(|(a, _)| a).filter(|a| crate::archive::is_vault(a))
    }
}

// --- Organizar la carpeta por tipo ---

pub struct OrganizeDlg {
    pub dir: PathBuf,
    /// Por categoría («Imágenes», «Documentos») en vez de por extensión («jpg», «pdf»).
    pub by_category: bool,
    pub plan: Vec<(PathBuf, PathBuf)>,
}

impl ExplorerApp {
    pub(super) fn open_organize(&mut self) {
        let dir = self.tab().path.clone();
        if self.tab().is_search() || !dir.is_dir() {
            self.notify("Abre la carpeta que quieras organizar", false);
            return;
        }
        let plan = crate::rules::organize_plan(&dir, false);
        if plan.is_empty() {
            self.notify("No hay archivos sueltos que organizar en esta carpeta", false);
            return;
        }
        self.organize = Some(OrganizeDlg { dir, by_category: false, plan });
    }

    pub(super) fn organize_window(&mut self, ctx: &egui::Context) {
        let Some(d) = self.organize.as_mut() else { return };
        let pal = self.pal.clone();
        let (mut go, mut close) = (false, false);
        let before = d.by_category;
        egui::Window::new("Organizar")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
            .show(ctx, |ui| {
                ui.set_width(440.0);
                let name = d.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| d.dir.display().to_string());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("\u{E8F1}").font(glyph_font(24.0)).color(pal.accent));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("Organizar «{name}»")).font(semibold(14.0)).color(pal.text));
                        ui.label(RichText::new("Crea una carpeta por tipo de archivo y mete en ella los archivos sueltos. Las carpetas que ya hay no se tocan, y Ctrl+Z lo deshace todo.").font(body(11.5)).color(pal.text2));
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Agrupar").font(body(12.0)).color(pal.text2));
                    ui.selectable_value(&mut d.by_category, false, "Por extensión").on_hover_text("pdf, html, jpg…: una carpeta por cada extensión");
                    ui.selectable_value(&mut d.by_category, true, "Por tipo").on_hover_text("Imágenes, Documentos, Vídeos, Código…");
                });
                ui.add_space(6.0);
                // Carpeta → cuántos archivos van a ella.
                let mut groups: Vec<(String, usize, bool)> = Vec::new();
                for (_, to) in &d.plan {
                    let f = to.parent().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    match groups.iter_mut().find(|g| g.0 == f) {
                        Some(g) => g.1 += 1,
                        None => {
                            let exists = to.parent().is_some_and(Path::is_dir);
                            groups.push((f, 1, exists));
                        }
                    }
                }
                groups.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
                egui::Frame::new().fill(pal.preview_bg).corner_radius(6).inner_margin(8.0).show(ui, |ui| {
                    let h = (groups.len() as f32 * 22.0).min(220.0);
                    egui::ScrollArea::vertical().min_scrolled_height(h).max_height(h).auto_shrink([false, true]).show(ui, |ui| {
                        for (f, n, exists) in &groups {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("\u{E8B7}").font(glyph_font(13.0)).color(pal.accent));
                                ui.label(RichText::new(f).font(semibold(12.0)).color(pal.text));
                                ui.label(RichText::new(format!("{n} archivo(s){}", if *exists { " · ya existe, se añaden" } else { "" })).font(body(11.5)).color(pal.text3));
                            });
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(RichText::new(format!("{} archivo(s) en {} carpeta(s). Lo que está abierto o a medio descargar se queda.", d.plan.len(), groups.len())).font(body(11.0)).color(pal.text3));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mac_button(ui, &pal, "Organizar", true).clicked() {
                            go = true;
                        }
                        if mac_button(ui, &pal, "Cancelar", false).clicked() {
                            close = true;
                        }
                    });
                });
                let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                go |= enter;
                close |= esc;
            });
        if d.by_category != before {
            d.plan = crate::rules::organize_plan(&d.dir, d.by_category);
        }
        if close {
            self.organize = None;
        } else if go {
            let d = self.organize.take().unwrap();
            let tx = self.tx.clone();
            spawn("organizar", move || {
                let (done, errors) = crate::rules::organize(&d.plan);
                let _ = tx.send(Msg::Organized(done, errors));
            });
        }
    }

    pub(super) fn organized(&mut self, done: Vec<(PathBuf, PathBuf)>, errors: Vec<String>) {
        let n = done.len();
        if !done.is_empty() {
            for (a, b) in &done {
                self.tags.renamed(a, b);
                crate::identity::renamed(a, b);
            }
            self.undo.push(super::undo::UndoOp::Moved(done));
            self.redo.clear();
        }
        let err = match errors.len() {
            0 => String::new(),
            1 => format!(" · no se pudo: {}", errors[0]),
            k => format!(" · {k} no se pudieron"),
        };
        self.notify(format!("{n} archivo(s) organizados en carpetas · Ctrl+Z lo deshace{err}"), !errors.is_empty());
        self.apply(super::Action::Refresh);
    }
}
