//! Lo que la vista rápida hace además de mostrar: reproducir vídeo y audio con sonido (el
//! reproductor de Windows en una ventana hija, con controles al estilo de QuickTime), comparar
//! dos archivos lado a lado y dejar seleccionar y copiar el texto.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

use egui::{self, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, TextureId, Ui, pos2, vec2};

use super::panels::paint_media;
use super::ui::{Palette, body, galley_trunc, semibold};
use super::{ExplorerApp, PvState};
use crate::core::format;
use crate::core::linediff::{self, Row};
use crate::win::player::{self, Player};
use crate::win::preview::Slot;

/// Dos archivos comparados en la vista rápida.
pub struct LookDiff {
    pub a: PathBuf,
    pub b: PathBuf,
    /// Líneas alineadas (cuando los dos son texto).
    rows: Option<Vec<Row>>,
    /// ¿Mismo contenido? (`None` = demasiado grandes para leerlos aquí.)
    same: Option<bool>,
}

const CONTROLS_H: f32 = 46.0;

/// ¿Se reproduce con el reproductor (vídeo o audio)?
pub fn playable(path: &Path) -> bool {
    let ext = crate::core::entry::ext_of(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    crate::win::preview::is_video(&ext) || player::is_audio(&ext)
}

impl ExplorerApp {
    /// Para probar sin teclado: elegir también este nombre al terminar de listar.
    pub fn select_also(&mut self, name: &str) {
        self.tab_mut().reselect.push(name.to_string());
    }

    /// Los dos archivos elegidos, si hay justo dos (para compararlos con Espacio).
    pub(super) fn look_pair(&self) -> Option<(PathBuf, PathBuf)> {
        let t = self.tab();
        if t.selected.len() != 2 {
            return None;
        }
        let mut sel: Vec<u32> = t.selected.iter().copied().collect();
        sel.sort_by_key(|&i| t.row_of(i));
        if sel.iter().any(|&i| t.items[i as usize].entry.is_dir()) {
            return None;
        }
        Some((t.item_path(sel[0]), t.item_path(sel[1])))
    }

    /// Cada fotograma: cierra el reproductor si ya no toca (vista rápida cerrada, otro archivo).
    pub(super) fn sync_player(&mut self, target: Option<&Path>) {
        let keep = self.quicklook && self.player.as_ref().is_some_and(|p| Some(p.path.as_path()) == target);
        if !keep {
            self.player = None;
        }
        if !self.quicklook {
            self.player_failed = None;
            self.look_diff = None;
        }
    }

    /// El cuerpo de la vista rápida con reproductor. Devuelve false si no se pudo abrir (entonces
    /// se muestran los fotogramas de siempre).
    pub(super) fn look_player(&mut self, ui: &mut Ui, rect: Rect, path: &Path, fallback: Option<TextureId>) -> bool {
        let Some(hwnd) = self.hwnd else { return false };
        if self.player_failed.as_deref() == Some(path) {
            return false;
        }
        if self.player.is_none() {
            match Player::open(hwnd, path) {
                Ok(p) => self.player = Some(p),
                Err(e) => {
                    self.player_failed = Some(path.to_path_buf());
                    self.notify(format!("No se puede reproducir: {e}"), true);
                    return false;
                }
            }
        }
        let pal = self.pal.clone();
        let p = self.player.as_mut().unwrap();
        if player::CLICKED.swap(false, Ordering::Relaxed) {
            p.toggle();
        }
        let area = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - CONTROLS_H));
        let video = p.has_video();
        let ppp = ui.ctx().pixels_per_point();
        if video == Some(false) {
            p.place(None);
            // Audio: la carátula (o el icono) y el nombre.
            let st = self.pv.get(&Slot::Look);
            let resp = ui.interact(area, Id::unique("audio-rapida"), Sense::click());
            if st.is_some_and(|s| s.image.is_some()) {
                paint_media(ui, area.shrink(30.0), &resp, st, fallback, &pal, false);
            } else if let Some(f) = fallback {
                let ir = Rect::from_center_size(area.center() - vec2(0.0, 20.0), vec2(160.0, 160.0));
                ui.painter().image(f, ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            if resp.clicked() {
                p.toggle();
            }
        } else {
            // El vídeo, ajustado al hueco con su proporción (fondo negro mientras se abre).
            let vr = match p.video_size() {
                Some((w, h)) => {
                    let s = (area.width() / w as f32).min(area.height() / h as f32);
                    Rect::from_center_size(area.center(), vec2(w as f32 * s, h as f32 * s))
                }
                None => area,
            };
            ui.painter().rect_filled(vr, 4.0, Color32::BLACK);
            let px = |v: f32| (v * ppp).round() as i32;
            p.place(Some([px(vr.left()), px(vr.top()), px(vr.width()), px(vr.height())]));
        }
        let ctrl = Rect::from_min_max(pos2(rect.left(), rect.bottom() - CONTROLS_H + 8.0), rect.max);
        controls(ui, ctrl, p, &pal);
        if ui.input(|i| i.key_pressed(egui::Key::K)) {
            p.toggle();
        }
        if p.is_playing() {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }
        true
    }

    /// Dos archivos lado a lado: el texto con las líneas distintas marcadas; lo demás, su vista
    /// previa. Arriba, si son iguales.
    pub(super) fn look_compare(&mut self, ui: &mut Ui, rect: Rect, a: &Path, b: &Path, fallbacks: [Option<TextureId>; 2]) {
        let pal = self.pal.clone();
        let fresh = self.look_diff.as_ref().is_none_or(|d| d.a != a || d.b != b);
        if fresh {
            let same = match (std::fs::metadata(a), std::fs::metadata(b)) {
                (Ok(ma), Ok(mb)) if ma.len() != mb.len() => Some(false),
                (Ok(ma), Ok(_)) if ma.len() <= 64 << 20 => Some(super::compare::same_content(a, b)),
                _ => None,
            };
            self.look_diff = Some(LookDiff { a: a.to_path_buf(), b: b.to_path_buf(), rows: None, same });
        }
        let ta = self.pv.get(&Slot::Look).filter(|s| s.path == a).and_then(|s| s.text.clone());
        let tb = self.pv.get(&Slot::Look2).filter(|s| s.path == b).and_then(|s| s.text.clone());
        let d = self.look_diff.as_mut().unwrap();
        if d.rows.is_none()
            && let (Some(x), Some(y)) = (&ta, &tb)
        {
            let la: Vec<&str> = x.lines().collect();
            let lb: Vec<&str> = y.lines().collect();
            d.rows = Some(linediff::diff(&la, &lb));
        }
        // Veredicto.
        let (verdict, color) = match d.same {
            Some(true) => ("Son idénticos (mismo contenido byte a byte)", pal.accent),
            Some(false) => ("Son distintos", pal.red),
            None => ("Mismo tamaño (demasiado grandes para leerlos aquí)", pal.text2),
        };
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), 22.0));
        ui.painter().text(top.center(), Align2::CENTER_CENTER, verdict, semibold(12.0), color);
        let mid = rect.center().x;
        let cols = [Rect::from_min_max(pos2(rect.left(), top.bottom() + 6.0), pos2(mid - 8.0, rect.bottom())), Rect::from_min_max(pos2(mid + 8.0, top.bottom() + 6.0), rect.max)];
        ui.painter().vline(mid, cols[0].y_range(), Stroke::new(1.0, pal.sep));
        if let (Some(rows), Some(x), Some(y)) = (d.rows.clone(), ta, tb) {
            let la: Vec<&str> = x.lines().collect();
            let lb: Vec<&str> = y.lines().collect();
            let changed = rows.iter().filter(|r| !r.same()).count();
            let note = format!("{} líneas distintas", format::group_thousands(changed as u64));
            ui.painter().text(pos2(rect.right(), top.center().y), Align2::RIGHT_CENTER, note, body(11.0), pal.text2);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(cols[0].min, rect.max)));
            let font = egui::FontId::monospace(12.0);
            let line_h = 17.0;
            let add = Color32::from_rgba_unmultiplied(48, 209, 88, if pal.dark { 50 } else { 40 });
            let del = Color32::from_rgba_unmultiplied(255, 69, 58, if pal.dark { 50 } else { 36 });
            egui::ScrollArea::both().id_salt("comparar-texto").auto_shrink(false).show_rows(&mut child, line_h, rows.len(), |ui, range| {
                for r in &rows[range] {
                    let (row, _) = ui.allocate_exact_size(vec2(rect.width(), line_h), Sense::hover());
                    for (k, (n, lines, tint)) in [(r.a, &la, del), (r.b, &lb, add)].into_iter().enumerate() {
                        let half = Rect::from_min_max(pos2(cols[k].left(), row.top()), pos2(cols[k].right(), row.bottom()));
                        match n {
                            Some(n) => {
                                if !r.same() {
                                    ui.painter().rect_filled(half, 0.0, tint);
                                }
                                ui.painter().text(pos2(half.left() + 34.0, half.center().y), Align2::RIGHT_CENTER, (n + 1).to_string(), egui::FontId::monospace(10.5), pal.text3);
                                let g = galley_trunc(ui.painter(), lines[n], font.clone(), pal.text, half.width() - 44.0);
                                ui.painter().galley(pos2(half.left() + 42.0, half.center().y - g.size().y / 2.0), g, pal.text);
                            }
                            None => {
                                ui.painter().rect_filled(half, 0.0, pal.sep.gamma_multiply(0.35));
                            }
                        }
                    }
                }
            });
        } else {
            for (k, (path, slot)) in [(a, Slot::Look), (b, Slot::Look2)].into_iter().enumerate() {
                let c = cols[k];
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let g = galley_trunc(ui.painter(), &name, semibold(12.0), pal.text, c.width());
                ui.painter().galley(pos2(c.center().x - g.size().x / 2.0, c.top()), g, pal.text);
                let info = std::fs::metadata(path).map(|m| format!("{} · {}", format::size_human(m.len()), m.modified().ok().map(|t| format::date(t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64))).unwrap_or_default())).unwrap_or_default();
                ui.painter().text(pos2(c.center().x, c.top() + 26.0), Align2::CENTER_TOP, info, body(11.0), pal.text2);
                let media = Rect::from_min_max(pos2(c.left(), c.top() + 48.0), c.max);
                let resp = ui.interact(media, Id::unique(("comparar", k)), Sense::hover());
                let st: Option<&PvState> = self.pv.get(&slot).filter(|s| s.path == path);
                paint_media(ui, media, &resp, st, fallbacks[k], &pal, true);
            }
        }
    }
}

/// Reproducir/pausa, tiempo, barra para moverse, silencio y volumen.
fn controls(ui: &mut Ui, r: Rect, p: &Player, pal: &Palette) {
    let (pos, dur) = p.times();
    let cy = r.center().y;
    let painter = ui.painter().clone();
    // Reproducir / pausa.
    let pc = pos2(r.left() + 18.0, cy);
    let pr = ui.interact(Rect::from_center_size(pc, vec2(30.0, 30.0)), Id::unique("reproducir"), Sense::click());
    painter.circle_filled(pc, 15.0, if pr.hovered() { pal.control_hover } else { pal.control });
    if p.is_playing() {
        for dx in [-3.5, 3.5] {
            painter.rect_filled(Rect::from_center_size(pc + vec2(dx, 0.0), vec2(3.5, 12.0)), 1.0, pal.text);
        }
    } else {
        painter.add(egui::Shape::convex_polygon(vec![pc + vec2(-4.0, -7.0), pc + vec2(7.0, 0.0), pc + vec2(-4.0, 7.0)], pal.text, Stroke::NONE));
    }
    if pr.on_hover_text("Reproducir o pausar (K, o clic en el vídeo)").clicked() {
        p.toggle();
    }
    // Tiempos.
    let t0 = time_text(pos);
    let t1 = dur.map(time_text).unwrap_or_else(|| "--:--".into());
    painter.text(pos2(r.left() + 44.0, cy), Align2::LEFT_CENTER, &t0, egui::FontId::monospace(11.5), pal.text2);
    let vol_w = 90.0;
    let right = r.right() - vol_w - 40.0;
    painter.text(pos2(right, cy), Align2::RIGHT_CENTER, &t1, egui::FontId::monospace(11.5), pal.text2);
    // Barra de posición.
    let bar = Rect::from_min_max(pos2(r.left() + 100.0, cy - 8.0), pos2(right - 56.0, cy + 8.0));
    let br = ui.interact(bar, Id::unique("posicion"), Sense::click_and_drag());
    let track = Rect::from_center_size(bar.center(), vec2(bar.width(), 4.0));
    painter.rect_filled(track, CornerRadius::same(2), pal.sep);
    if let Some(d) = dur {
        let frac = (pos as f32 / d as f32).clamp(0.0, 1.0);
        painter.rect_filled(Rect::from_min_size(track.min, vec2(track.width() * frac, 4.0)), CornerRadius::same(2), pal.accent);
        painter.circle_filled(pos2(track.left() + track.width() * frac, cy), if br.hovered() || br.dragged() { 6.0 } else { 4.5 }, pal.accent);
        if (br.clicked() || br.dragged())
            && let Some(m) = br.interact_pointer_pos()
        {
            let f = ((m.x - track.left()) / track.width()).clamp(0.0, 1.0);
            p.seek((d as f32 * f) as u64);
        }
        if let Some(h) = br.hover_pos() {
            let f = ((h.x - track.left()) / track.width()).clamp(0.0, 1.0);
            br.on_hover_text(time_text((d as f32 * f) as u64));
        }
    }
    // Silencio y volumen.
    let mc = pos2(r.right() - vol_w - 20.0, cy);
    let mr = ui.interact(Rect::from_center_size(mc, vec2(22.0, 22.0)), Id::unique("silencio"), Sense::click());
    let muted = p.muted();
    painter.text(mc, Align2::CENTER_CENTER, if muted { '\u{E74F}' } else { '\u{E767}' }, super::ui::glyph_font(14.0), if mr.hovered() { pal.text } else { pal.text2 });
    if mr.on_hover_text(if muted { "Quitar el silencio" } else { "Silenciar" }).clicked() {
        p.set_muted(!muted);
    }
    let vb = Rect::from_min_max(pos2(r.right() - vol_w, cy - 8.0), pos2(r.right() - 4.0, cy + 8.0));
    let vr = ui.interact(vb, Id::unique("volumen"), Sense::click_and_drag());
    let vt = Rect::from_center_size(vb.center(), vec2(vb.width(), 4.0));
    let v = if muted { 0.0 } else { p.volume() };
    painter.rect_filled(vt, CornerRadius::same(2), pal.sep);
    painter.rect_filled(Rect::from_min_size(vt.min, vec2(vt.width() * v, 4.0)), CornerRadius::same(2), pal.text2);
    painter.circle_filled(pos2(vt.left() + vt.width() * v, cy), 4.5, pal.text2);
    if (vr.clicked() || vr.dragged())
        && let Some(m) = vr.interact_pointer_pos()
    {
        if muted {
            p.set_muted(false);
        }
        p.set_volume(((m.x - vt.left()) / vt.width()).clamp(0.0, 1.0));
    }
}

fn time_text(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}
