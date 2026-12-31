//! Ventana «Recibir del teléfono»: enciende el servidor de la red local, enseña el código QR y
//! lo que va llegando.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use egui::{self, Align2, Color32, ColorImage, RichText, TextureOptions, vec2};

use super::ui::{body, semibold, wide_button};
use super::{Action, ExplorerApp};
use crate::core::format;

#[derive(Default)]
pub struct Phone {
    pub open: bool,
    pub server: Option<crate::lan::Receiver>,
    pub qr: Option<egui::TextureHandle>,
    pub error: Option<String>,
    /// Llegadas ya avisadas (índices de `events`).
    pub notified: usize,
}

pub(super) fn default_dest() -> PathBuf {
    dirs::download_dir().unwrap_or_else(std::env::temp_dir).join("Del teléfono")
}

impl ExplorerApp {
    pub(crate) fn phone_start(&mut self) {
        let ctx = self.ctx.clone();
        match crate::lan::start(self.settings.phone_dest.clone().filter(|p| p.is_dir()).unwrap_or_else(default_dest), move || ctx.request_repaint()) {
            Ok(rx) => {
                self.phone.qr = crate::lan::qr(&rx.url).map(|(w, px)| {
                    // 6 px por módulo y 4 módulos de margen blanco (lo que piden los lectores).
                    let (s, q) = (6usize, 4usize);
                    let side = (w + 2 * q) * s;
                    let mut img = ColorImage::new([side, side], vec![Color32::WHITE; side * side]);
                    for y in 0..w {
                        for x in 0..w {
                            if px[y * w + x] {
                                for dy in 0..s {
                                    for dx in 0..s {
                                        img[((x + q) * s + dx, (y + q) * s + dy)] = Color32::BLACK;
                                    }
                                }
                            }
                        }
                    }
                    self.ctx.load_texture("qr teléfono", img, TextureOptions::NEAREST)
                });
                self.phone.server = Some(rx);
                self.phone.error = None;
                self.phone.notified = 0;
            }
            Err(e) => self.phone.error = Some(e),
        }
    }

    /// Avisos de lo que termina de llegar (aunque la ventana esté cerrada).
    pub(super) fn phone_poll(&mut self) {
        let Some(rx) = &self.phone.server else { return };
        let mut msgs = Vec::new();
        {
            let ev = rx.events.lock().unwrap();
            // Se avisa en orden: hasta la primera que aún no ha acabado.
            while self.phone.notified < ev.len() && ev[self.phone.notified].done {
                let e = &ev[self.phone.notified];
                msgs.push(match &e.error {
                    None => (format!("Recibido del teléfono: «{}»", e.path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), false),
                    Some(x) => (format!("No llegó «{}»: {x}", e.name), true),
                });
                self.phone.notified += 1;
            }
        }
        for (m, err) in msgs {
            self.notify(m, err);
        }
    }

    pub(super) fn phone_window(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if !self.phone.open {
            return;
        }
        let pal = self.pal.clone();
        let here = self.tab().path.clone();
        let can_here = !self.tab().is_search() && here.is_dir();
        let mut start = false;
        let mut stop = false;
        let mut close = false;
        egui::Window::new("Recibir del teléfono")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, -10.0))
            .fixed_size(vec2(340.0, 0.0))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    ui.label(RichText::new("\u{E8EA}").font(super::ui::glyph_font(28.0)).color(pal.accent));
                    ui.label(RichText::new("Teléfono por la red local").font(semibold(15.0)).color(pal.text));
                    ui.add_space(4.0);
                    let Some(rx) = &self.phone.server else {
                        ui.label(
                            RichText::new("El explorador abre una página en tu red Wi‑Fi. Desde el móvil eliges fotos, vídeos o lo que quieras y llegan aquí. Nada pasa por internet.")
                                .font(body(12.0))
                                .color(pal.text2),
                        );
                        if let Some(e) = &self.phone.error {
                            ui.add_space(4.0);
                            ui.label(RichText::new(e).color(pal.red));
                        }
                        ui.add_space(10.0);
                        if wide_button(ui, &pal, "Activar", true).clicked() {
                            start = true;
                        }
                        if wide_button(ui, &pal, "Cancelar", false).clicked() {
                            close = true;
                        }
                        return;
                    };
                    ui.label(RichText::new("Apunta la cámara del móvil al código (en la misma red Wi‑Fi que este PC).").font(body(12.0)).color(pal.text2));
                    ui.add_space(8.0);
                    if let Some(t) = &self.phone.qr {
                        ui.add(egui::Image::new(t).fit_to_exact_size(vec2(200.0, 200.0)).corner_radius(8.0));
                    }
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(&rx.url).monospace().size(11.0).color(pal.text)).selectable(true));
                    ui.label(RichText::new("o escribe esta dirección en el navegador del móvil").font(body(10.5)).color(pal.text3));
                    ui.add_space(8.0);
                    let dest = rx.dest.lock().unwrap().clone();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Guardar en:").color(pal.text2));
                        let name = dest.file_name().map_or_else(|| dest.display().to_string(), |n| n.to_string_lossy().into_owned());
                        if ui.link(name).on_hover_text(dest.display().to_string()).clicked() {
                            let _ = std::fs::create_dir_all(&dest);
                            actions.push(Action::Navigate(dest.clone()));
                        }
                    });
                    ui.horizontal(|ui| {
                        if can_here && dest != here && ui.button("Usar la carpeta actual").clicked() {
                            *rx.dest.lock().unwrap() = here.clone();
                        }
                        if dest != default_dest() && ui.button("Volver a «Del teléfono»").clicked() {
                            *rx.dest.lock().unwrap() = default_dest();
                        }
                    });
                    // Lo que el PC comparte para descargar en el teléfono.
                    let mut remove: Option<usize> = None;
                    {
                        let sh = rx.shared.lock().unwrap();
                        if sh.iter().any(|p| !p.as_os_str().is_empty()) {
                            ui.add_space(6.0);
                            ui.separator();
                            let n = rx.downloads.load(Ordering::Relaxed);
                            let title = if n > 0 { format!("Para descargar en el móvil · {}", format::count(n, "descarga", "descargas")) } else { "Para descargar en el móvil".to_string() };
                            ui.label(RichText::new(title).font(semibold(11.5)).color(pal.text2));
                            for (i, p) in sh.iter().enumerate().filter(|(_, p)| !p.as_os_str().is_empty()).take(8) {
                                ui.horizontal(|ui| {
                                    ui.add(egui::Label::new(RichText::new(p.file_name().unwrap_or_default().to_string_lossy()).font(body(12.0)).color(pal.text)).truncate());
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("✕").on_hover_text("Dejar de compartir").clicked() {
                                            remove = Some(i);
                                        }
                                    });
                                });
                            }
                            let live = sh.iter().filter(|p| !p.as_os_str().is_empty()).count();
                            if live > 8 {
                                ui.label(RichText::new(format!("y {} más", live - 8)).color(pal.text3));
                            }
                        }
                    }
                    if let Some(i) = remove {
                        // Se deja el hueco: los enlaces del móvil van por posición.
                        rx.shared.lock().unwrap()[i] = PathBuf::new();
                    }
                    // Lo último que ha llegado (o está llegando).
                    let ev = rx.events.lock().unwrap();
                    if !ev.is_empty() {
                        ui.add_space(6.0);
                        ui.separator();
                        for e in ev.iter().rev().take(6) {
                            ui.horizontal(|ui| {
                                ui.add(egui::Label::new(RichText::new(&e.name).font(body(12.0)).color(pal.text)).truncate());
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (txt, c) = match (&e.error, e.done) {
                                        (Some(_), _) => ("Error".to_string(), pal.red),
                                        (None, true) => (format!("{} ✓", format::size_human(e.size)), Color32::from_rgb(52, 199, 89)),
                                        (None, false) => {
                                            let got = e.got.load(Ordering::Relaxed);
                                            (format!("{:.0} %", got as f64 * 100.0 / e.size.max(1) as f64), pal.accent)
                                        }
                                    };
                                    ui.label(RichText::new(txt).font(body(11.0)).color(c));
                                });
                            });
                        }
                        if ev.iter().any(|e| !e.done) {
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
                        }
                    }
                    drop(ev);
                    ui.add_space(10.0);
                    if wide_button(ui, &pal, "Listo", true).on_hover_text("Cierra la ventana; se sigue recibiendo hasta que lo detengas").clicked() {
                        close = true;
                    }
                    if wide_button(ui, &pal, "Dejar de recibir", false).clicked() {
                        stop = true;
                    }
                });
            });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }
        if start {
            self.phone_start();
        }
        if stop {
            self.phone.server = None;
            self.phone.qr = None;
            self.notify("Ya no se reciben archivos del teléfono", false);
            close = true;
        }
        if close {
            self.phone.open = false;
        }
    }
}
