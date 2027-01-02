//! Ventana de Configuración (Ctrl+,), como los Ajustes de una app de macOS: pestañas arriba
//! (General, Búsqueda, Teléfono, Atajos, Sistema) y cada opción con su explicación.

use egui::{self, Align2, RichText, vec2};

use super::ui::{body, semibold, wide_button};
use super::keymap::{self, Keymap};
use super::{Action, ExplorerApp};
use crate::settings::{Scope, ViewMode};
use crate::win::registry;

const TABS: [(&str, &str); 6] = [("\u{E713}", "General"), ("\u{E721}", "Búsqueda"), ("\u{E8EA}", "Teléfono"), ("\u{E765}", "Atajos"), ("\u{E770}", "Sistema"), ("\u{E790}", "Apariencia")];
/// Orden en pantalla (los números de pestaña se quedan como estaban).
const ORDER: [usize; 6] = [0, 5, 1, 2, 3, 4];


#[derive(Default)]
pub struct Prefs {
    pub open: bool,
    pub tab: usize,
    pub note: Option<String>,
    /// Grabando un atajo: (orden, añadir en vez de reemplazar).
    pub recording: Option<(&'static str, bool)>,
}

fn row(ui: &mut egui::Ui, title: &str, help: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width(300.0);
            ui.label(RichText::new(title).font(body(12.5)));
            if !help.is_empty() {
                ui.label(RichText::new(help).font(body(11.0)).weak());
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
}

impl ExplorerApp {
    pub(super) fn prefs_window(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if !self.prefs.open {
            return;
        }
        let pal = self.pal.clone();
        let mut close = false;
        let mut save = false;
        if let Some((id, add)) = self.prefs.recording
            && let Some(combo) = ctx.input_mut(keymap::capture)
        {
            self.prefs.recording = None;
            if combo.key != egui::Key::Escape || combo.ctrl || combo.alt || combo.shift {
                self.prefs.note = None;
                if let Some(other) = self.keymap.owner(combo, id) {
                    let rest: Vec<_> = self.keymap.combos(other.id).iter().copied().filter(|c| *c != combo).collect();
                    self.keymap.set(other.id, rest);
                    self.prefs.note = Some(format!("{} lo usaba «{}»: se le quitó.", combo.display(), other.label));
                }
                let mut list = if add { self.keymap.combos(id).to_vec() } else { Vec::new() };
                if !list.contains(&combo) {
                    list.push(combo);
                }
                self.keymap.set(id, list);
                self.settings.shortcuts = keymap::overrides_from(&self.keymap);
                save = true;
            }
        }
        egui::Window::new("Configuración")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, -10.0))
            .fixed_size(vec2(560.0, 440.0))
            .show(ctx, |ui| {
                // Pestañas con icono, como en los Ajustes de macOS.
                ui.horizontal(|ui| {
                    let w = 560.0 / TABS.len() as f32;
                    for k in ORDER {
                        let (g, name) = TABS[k];
                        let on = self.prefs.tab == k;
                        let (rect, r) = ui.allocate_exact_size(vec2(w - 6.0, 48.0), egui::Sense::click());
                        if on {
                            ui.painter().rect_filled(rect, 8.0, pal.control);
                        } else if r.hovered() {
                            ui.painter().rect_filled(rect, 8.0, pal.control.gamma_multiply(0.5));
                        }
                        let c = if on { pal.accent } else { pal.text2 };
                        ui.painter().text(rect.center() - vec2(0.0, 8.0), Align2::CENTER_CENTER, g, super::ui::glyph_font(17.0), c);
                        ui.painter().text(rect.center() + vec2(0.0, 13.0), Align2::CENTER_CENTER, name, body(11.0), if on { pal.text } else { pal.text2 });
                        if r.clicked() {
                            self.prefs.tab = k;
                            self.prefs.note = None;
                        }
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().max_height(330.0).auto_shrink(false).show(ui, |ui| {
                    match self.prefs.tab {
                        0 => {
                            row(ui, "Botones de la ventana", "Cerrar, minimizar y maximizar", |ui| {
                                for (right, name) in [(true, "A la derecha"), (false, "A la izquierda")] {
                                    if ui.selectable_label(self.settings.controls_right == right, name).clicked() {
                                        self.settings.controls_right = right;
                                        save = true;
                                    }
                                }
                            });
                            row(ui, "Iconos de los archivos", "Por extensión, al estilo Material, o los de Windows", |ui| {
                                for (on, name) in [(true, "Material"), (false, "Windows")] {
                                    if ui.selectable_label(self.settings.material_icons == on, name).clicked() {
                                        self.settings.material_icons = on;
                                        save = true;
                                    }
                                }
                            });
                            row(ui, "Vista de las carpetas nuevas", "Cada pestaña recuerda la suya", |ui| {
                                for (v, name) in [(ViewMode::Gallery, "Galería"), (ViewMode::Columns, "Columnas"), (ViewMode::List, "Lista"), (ViewMode::Icons, "Iconos")] {
                                    if ui.selectable_label(self.settings.view == v, name).clicked() {
                                        self.settings.view = v;
                                        save = true;
                                    }
                                }
                            });
                            let mut b = self.settings.show_hidden;
                            row(ui, "Mostrar elementos ocultos", "También los que empiezan por punto (Ctrl+H)", |ui| {
                                if ui.checkbox(&mut b, "").changed() {
                                    actions.push(Action::ToggleHidden);
                                }
                            });
                            let mut b = self.settings.sidebar;
                            row(ui, "Barra lateral", "Favoritos, ubicaciones, búsquedas y etiquetas", |ui| {
                                if ui.checkbox(&mut b, "").changed() {
                                    self.settings.sidebar = b;
                                    save = true;
                                }
                            });
                            let mut b = self.settings.preview;
                            row(ui, "Panel de vista previa", "Imágenes, vídeo, PDF, texto y propiedades a la derecha", |ui| {
                                if ui.checkbox(&mut b, "").changed() {
                                    self.settings.preview = b;
                                    save = true;
                                }
                            });
                            let mut b = self.settings.path_bar;
                            row(ui, "Barra de ruta", "Las carpetas por encima, abajo", |ui| {
                                if ui.checkbox(&mut b, "").changed() {
                                    self.settings.path_bar = b;
                                    save = true;
                                }
                            });
                        }
                        5 => {
                            save |= self.appearance_tab(ui);
                        }
                        1 => {
                            let mut b = self.settings.index_drives;
                            row(ui, "Indexar las unidades", "Busca en todo el equipo al instante. Se mantiene al día con el diario de Windows", |ui| {
                                if ui.checkbox(&mut b, "").changed() {
                                    self.set_index(b);
                                }
                            });
                            row(ui, "Soltar el índice tras", "Minutos sin buscar en una unidad para liberar su memoria (vuelve en ~80 ms al buscar)", |ui| {
                                let mut m = self.settings.index_sleep_min;
                                let r = ui.add(egui::DragValue::new(&mut m).range(0..=240).suffix(" min").speed(0.5));
                                if r.changed() {
                                    self.settings.index_sleep_min = m;
                                    crate::search::service::set_sleep_minutes(m);
                                    save = true;
                                }
                                r.on_hover_text("0 = nunca");
                            });
                            let running = self.mft_running;
                            let fast = self.settings.fast_index;
                            row(
                                ui,
                                "Índice rápido (MFT + diario USN)",
                                "Como Everything: sigue los cambios con el diario de NTFS en vez de vigilar carpetas y rehace el índice leyendo la MFT, sin volver a pedir permiso. Windows pide permiso al activarlo y al quitarlo",
                                |ui| {
                                    let mut b = fast;
                                    if ui.add_enabled(!running, egui::Checkbox::new(&mut b, "")).changed() {
                                        actions.push(Action::FastIndex(b));
                                    }
                                },
                            );
                            if fast {
                                let here = env!("CARGO_PKG_VERSION");
                                match crate::win::fastindex::installed_version() {
                                    None => row(ui, "El ayudante no está", "Se quitó por fuera: mientras tanto se busca como siempre", |ui| {
                                        if ui.add_enabled(!running, egui::Button::new("Volver a ponerlo")).clicked() {
                                            actions.push(Action::FastIndex(true));
                                        }
                                    }),
                                    Some(v) if v != here => row(ui, &format!("Ayudante de la versión {v}"), "Lince se actualizó: conviene poner el ayudante de esta versión (pide permiso)", |ui| {
                                        if ui.add_enabled(!running, egui::Button::new("Actualizar")).clicked() {
                                            actions.push(Action::FastIndex(true));
                                        }
                                    }),
                                    Some(_) => {}
                                }
                            }
                            row(
                                ui,
                                "Indexar desde la MFT",
                                if fast { "Rehace ya los índices de todas las unidades NTFS leyendo la MFT" } else { "Lee la tabla maestra de NTFS como Everything: segundos en vez de minutos. Pide permiso de administrador" },
                                |ui| {
                                    if ui.add_enabled(!running, egui::Button::new(if running { "Indexando…" } else { "Indexar ahora" })).clicked() {
                                        actions.push(Action::MftIndex);
                                    }
                                },
                            );
                            row(ui, "Dónde buscar por defecto", "", |ui| {
                                for (s, name) in [(Scope::ThisFolder, "Solo la carpeta"), (Scope::Subfolders, "Carpeta y subcarpetas"), (Scope::Everywhere, "Este equipo")] {
                                    if ui.selectable_label(self.settings.scope == s, name).clicked() {
                                        actions.push(Action::SetScope(s));
                                    }
                                }
                            });
                            ui.add_space(10.0);
                            ui.label(RichText::new("Sintaxis: tipo:  tamaño:  fecha:  ruta:  contiene:  ext:  re:  \"frase\"  a|b  -excluir").font(body(11.0)).color(pal.text3));
                        }
                        2 => {
                            let dest = self.settings.phone_dest.clone().unwrap_or_else(super::phone::default_dest);
                            row(ui, "Guardar lo que llega en", &dest.display().to_string(), |ui| {
                                if self.settings.phone_dest.is_some() && ui.button("Por defecto").clicked() {
                                    self.settings.phone_dest = None;
                                    save = true;
                                }
                                let here = self.tab().path.clone();
                                if here.is_dir() && here != dest && ui.button("Usar la carpeta actual").clicked() {
                                    self.settings.phone_dest = Some(here);
                                    save = true;
                                }
                            });
                            let on = self.phone.server.is_some();
                            row(ui, "Recibir y enviar por la red local", if on { "Activado: el móvil puede abrir la página" } else { "Desactivado" }, |ui| {
                                if ui.button(if on { "Ver el código QR" } else { "Activar…" }).clicked() {
                                    actions.push(Action::PhoneReceive);
                                    close = true;
                                }
                            });
                            ui.add_space(10.0);
                            ui.label(RichText::new("Para enviar al móvil: clic derecho en un archivo → «Enviar al teléfono». La dirección lleva un código aleatorio y solo funciona mientras está activado.").font(body(11.0)).color(pal.text3));
                        }
                        3 => {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Clic en un atajo para cambiarlo; «+» añade otro.").font(body(11.0)).color(pal.text3));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if !self.settings.shortcuts.is_empty() && ui.small_button("Restaurar todos").clicked() {
                                        self.settings.shortcuts.clear();
                                        self.keymap = Keymap::new(&self.settings.shortcuts);
                                        self.prefs.recording = None;
                                        save = true;
                                    }
                                });
                            });
                            if let Some(n) = &self.prefs.note {
                                ui.label(RichText::new(n).font(body(11.0)).color(egui::Color32::from_rgb(230, 140, 30)));
                            }
                            egui::Grid::new("atajos").num_columns(2).spacing(vec2(20.0, 5.0)).striped(true).show(ui, |ui| {
                                for cmd in keymap::COMMANDS {
                                    ui.label(RichText::new(cmd.label).font(body(12.0))).on_hover_text(if cmd.scope == keymap::Scope::Global { "Funciona en toda la ventana" } else { "Funciona con el foco en la lista de archivos" });
                                    ui.horizontal(|ui| {
                                        let rec = self.prefs.recording.filter(|r| r.0 == cmd.id);
                                        let hint = self.keymap.hint(cmd.id);
                                        let text = match rec {
                                            Some(_) => "Pulsa la combinación… (Esc cancela)".to_string(),
                                            None if hint.is_empty() => "—".to_string(),
                                            None => hint,
                                        };
                                        let color = if rec.is_some() { pal.accent } else { pal.text2 };
                                        if ui.add(egui::Button::new(RichText::new(text).font(body(12.0)).color(color)).frame(false)).on_hover_text("Cambiar").clicked() {
                                            self.prefs.recording = Some((cmd.id, false));
                                        }
                                        if rec.is_none() {
                                            if ui.small_button("+").on_hover_text("Añadir otra combinación").clicked() {
                                                self.prefs.recording = Some((cmd.id, true));
                                            }
                                            if !self.keymap.combos(cmd.id).is_empty() && ui.small_button("✕").on_hover_text("Sin atajo").clicked() {
                                                self.keymap.set(cmd.id, Vec::new());
                                                self.settings.shortcuts = keymap::overrides_from(&self.keymap);
                                                save = true;
                                            }
                                            if self.settings.shortcuts.contains_key(cmd.id) && ui.small_button("↺").on_hover_text("Volver al de siempre").clicked() {
                                                self.settings.shortcuts.remove(cmd.id);
                                                self.keymap = Keymap::new(&self.settings.shortcuts);
                                                save = true;
                                            }
                                        }
                                    });
                                    ui.end_row();
                                }
                                ui.label(RichText::new("Paleta desde cualquier app").font(body(12.0)));
                                ui.label(RichText::new("Ctrl+Alt+Espacio").font(body(12.0)).color(pal.text2));
                                ui.end_row();
                            });
                            let mut b = self.settings.global_hotkey;
                            row(ui, "Atajo global Ctrl+Alt+Espacio", "Funciona desde cualquier aplicación (al volver a abrir el explorador)", |ui| {
                                if ui.checkbox(&mut b, "").changed() {
                                    self.settings.global_hotkey = b;
                                    save = true;
                                }
                            });
                            let mut m = self.settings.hotkey_mini;
                            row(ui, "El atajo abre Lince Mini", "Una ventanita encima de lo que uses (Premiere, Blender, tu editor) para buscar un archivo y arrastrarlo ahí. Si no, abre Lince entero con la paleta", |ui| {
                                if ui.checkbox(&mut m, "").changed() {
                                    self.settings.hotkey_mini = m;
                                    crate::win::window::HOTKEY_MINI.store(m, std::sync::atomic::Ordering::Relaxed);
                                    save = true;
                                }
                            });
                        }
                        _ => {
                            let mut bg = self.settings.background;
                            row(ui, "Quedarse en segundo plano al cerrar", "Volver a abrirlo es instantáneo. Mientras está escondido devuelve casi toda la memoria. Ctrl+Q lo cierra del todo", |ui| {
                                if ui.checkbox(&mut bg, "").changed() {
                                    self.settings.background = bg;
                                    save = true;
                                }
                            });
                            let base = registry::CLASSES;
                            let mut menu = registry::context_menu_on(base);
                            row(ui, "«Abrir en Explorador» en el menú contextual", "En carpetas, unidades y el fondo de las carpetas del Explorador de Windows", |ui| {
                                if ui.checkbox(&mut menu, "").changed() {
                                    self.prefs.note = Some(match registry::set_context_menu(menu, base) {
                                        Ok(()) if menu => "Añadido al menú contextual".into(),
                                        Ok(()) => "Quitado del menú contextual".into(),
                                        Err(e) => e,
                                    });
                                }
                            });
                            let mut wine = registry::win_e_on(base);
                            row(ui, "Win+E abre este explorador", "En «Este equipo», con tus unidades y carpetas. Al quitarlo vuelve el de Windows", |ui| {
                                if ui.checkbox(&mut wine, "").changed() {
                                    let r = registry::set_win_e(wine, base);
                                    // El registro (para cuando el explorador está cerrado) y el gancho de
                                    // teclado (Windows 11 reciente ya no mira el registro para Win+E).
                                    crate::win::window::win_e_hook(wine && r.is_ok());
                                    self.prefs.note = Some(match r {
                                        Ok(()) if wine => "Win+E abre ahora este explorador".into(),
                                        Ok(()) => "Win+E vuelve a abrir el Explorador de Windows".into(),
                                        Err(e) => e,
                                    });
                                }
                            });
                            let mut def = registry::default_on(base);
                            row(ui, "Abrir las carpetas con este explorador", "Doble clic en carpetas del escritorio y «Abrir carpeta» de otras apps. Se puede quitar cuando quieras", |ui| {
                                if ui.checkbox(&mut def, "").changed() {
                                    self.prefs.note = Some(match registry::set_default(def, base) {
                                        Ok(()) if def => "Ahora las carpetas se abren aquí".into(),
                                        Ok(()) => "Las carpetas vuelven a abrirse con el Explorador de Windows".into(),
                                        Err(e) => e,
                                    });
                                }
                            });
                            ui.add_space(10.0);
                            ui.label(RichText::new("Solo se toca la configuración de tu usuario (HKEY_CURRENT_USER), sin permisos de administrador.").font(body(11.0)).color(pal.text3));
                        }
                    }
                    if let Some(n) = &self.prefs.note {
                        ui.add_space(8.0);
                        ui.label(RichText::new(n).font(semibold(11.5)).color(pal.accent));
                    }
                });
                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.set_max_width(120.0);
                    if wide_button(ui, &pal, "Listo", true).clicked() {
                        close = true;
                    }
                });
            });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }
        if save {
            self.settings.save();
        }
        if close {
            self.prefs.open = false;
            self.prefs.recording = None;
            self.prefs.note = None;
        }
    }
}
