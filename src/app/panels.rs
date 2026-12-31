//! Panel de vista previa (a la derecha, como en Reeder), vista rápida con Espacio (como Quick Look
//! del Finder) y vídeo que se mueve al pasar el ratón por encima.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{self, Align2, Color32, CornerRadius, Id, Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextureId, Ui, pos2, vec2};

use super::ui::{BIG, body, galley_trunc, kind_name, mac_button, semibold, draw_tag_dots};
use super::{Action, ExplorerApp, PvState, icon_lookup};
use crate::core::format;
use crate::win::icons::{IconKey, IconSize};
use crate::win::preview::Slot;

impl ExplorerApp {
    /// Pide lo que haga falta para el panel y la vista rápida según lo seleccionado.
    pub(super) fn sync_previews(&mut self, ctx: &egui::Context) {
        let target = self.preview_target();
        if self.settings.preview {
            self.want_preview(Slot::Panel, target.clone());
        } else {
            self.want_preview(Slot::Panel, None);
        }
        if self.quicklook && target.is_none() {
            self.quicklook = false;
        }
        // La galería usa el mismo hueco grande que la vista rápida.
        let gallery = self.tab().view_mode == crate::settings::ViewMode::Gallery && !self.showing_disk_map() && !self.showing_dupes();
        // Con dos archivos elegidos, la vista rápida los compara: uno en cada hueco.
        let pair = if self.quicklook { self.look_pair() } else { None };
        self.sync_player(if pair.is_none() { target.as_ref().map(|(p, _)| p.as_path()) } else { None });
        if let Some((a, b)) = pair {
            self.want_preview(Slot::Look, Some((a, false)));
            self.want_preview(Slot::Look2, Some((b, false)));
        } else if self.quicklook || gallery {
            self.want_preview(Slot::Look, target);
            self.want_preview(Slot::Look2, None);
        } else {
            self.want_preview(Slot::Look, None);
            self.want_preview(Slot::Look2, None);
        }
        // Los vídeos se mueven solos: hay que repintar mientras se ven.
        let moving = self.pv.values().any(|st| st.frames.iter().flatten().count() > 1);
        if moving {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
    }

    /// Lo que está bajo el ratón cambió: el vídeo empieza a moverse si se queda un momento encima.
    pub(super) fn update_hover(&mut self, target: Option<PathBuf>) {
        // Con la vista doble se junta lo de los dos lados y se decide al final.
        if let Some(acc) = self.split_hover.as_mut() {
            if target.is_some() {
                *acc = target;
            }
            return;
        }
        match (target, &self.hover) {
            (Some(p), Some((h, since))) if *h == p => {
                if since.elapsed() > Duration::from_millis(350) {
                    self.want_preview(Slot::Hover, Some((p, false)));
                }
                self.ctx.request_repaint_after(Duration::from_millis(100));
            }
            (Some(p), _) => {
                self.hover = Some((p, Instant::now()));
                self.want_preview(Slot::Hover, None);
                self.ctx.request_repaint_after(Duration::from_millis(380));
            }
            (None, Some(_)) => {
                self.hover = None;
                self.want_preview(Slot::Hover, None);
            }
            (None, None) => {}
        }
    }

    fn icon_large(&mut self, key: IconKey, sample: Option<PathBuf>) -> Option<TextureId> {
        icon_lookup(&mut self.icon_cache, &self.icons, key, IconSize::Large, sample)
    }

    // --- Panel de la derecha ---

    pub(super) fn preview_pane(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let res = egui::Panel::right("previa")
            .resizable(true)
            .show_separator_line(true)
            .default_size(self.settings.preview_width)
            .size_range(240.0..=760.0)
            .frame(egui::Frame::new().fill(pal.preview_bg).inner_margin(Margin { left: 20, right: 20, top: 16, bottom: 10 }))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("previa").auto_shrink(false).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    self.preview_contents(ui, actions);
                });
            });
        let w = res.response.rect.width();
        if (w - self.settings.preview_width).abs() > 0.5 && !ui.input(|i| i.pointer.any_down()) {
            self.settings.preview_width = w;
            self.settings.save();
        }
    }

    fn preview_contents(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let w = ui.available_width();
        let t = self.tab();
        let n_sel = t.selected.len();

        // Varios seleccionados: cuántos y cuánto ocupan.
        if n_sel > 1 {
            let (size, dirs) = t.selected_size();
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(96.0, 80.0), Sense::hover());
                for k in 0..3 {
                    let rr = Rect::from_center_size(r.center() + vec2(k as f32 * 6.0 - 6.0, k as f32 * -6.0 + 6.0), vec2(70.0, 56.0));
                    ui.painter().rect(rr, 8.0, pal.bg, Stroke::new(1.0, pal.sep), StrokeKind::Inside);
                }
                ui.add_space(10.0);
                ui.label(RichText::new(format!("{n_sel} elementos")).font(semibold(19.0)).color(pal.text));
                let mut s = format::size_human(size);
                if dirs > 0 {
                    s.push_str(&format!(" · {dirs} carpetas (sin contar su contenido)"));
                }
                ui.label(RichText::new(s).font(body(12.0)).color(pal.text2));
                ui.add_space(14.0);
                if mac_button(ui, &pal, "Vista rápida", false).clicked() {
                    self.quicklook = true;
                }
            });
            return;
        }

        let Some((path, is_dir)) = self.preview_target() else {
            // Nada seleccionado: la carpeta que se ve.
            let t = self.tab();
            let title = match self.drives.iter().find(|d| d.root == t.path) {
                Some(d) => d.display_name(),
                None => self.title_of(t),
            };
            let n = t.view.len();
            let path = t.path.clone();
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                let key = if path.parent().is_none() { IconKey::Path(path.clone()) } else { IconKey::Folder };
                if let Some(tex) = self.icon_large(key, None) {
                    ui.add(egui::Image::new((tex, vec2(96.0, 96.0))));
                }
                ui.add_space(8.0);
                ui.label(RichText::new(title).font(semibold(19.0)).color(pal.text));
                ui.label(RichText::new(format::count(n as u64, "elemento", "elementos")).font(body(12.0)).color(pal.text2));
            });
            return;
        };

        let t = self.tab();
        let Some(i) = t.cursor.filter(|c| t.selected.contains(c)).or_else(|| t.selected.iter().next().copied()) else { return };
        let e = t.items[i as usize].entry.clone();
        let parent = t.items[i as usize].parent.clone();
        let search = t.is_search();
        let ext = e.ext();

        // Imagen, vídeo o icono grande.
        let fallback_key = IconKey::for_entry(path.parent().unwrap_or(&path), &e.name, is_dir, &ext);
        let sample = matches!(fallback_key, IconKey::Ext(_)).then(|| path.clone());
        let fallback = self.icon_large(fallback_key, sample);
        let has_media = self.pv.get(&Slot::Panel).is_some_and(|st| st.image.is_some() || st.frames.iter().any(|f| f.is_some()));
        let media_h = if has_media { (w * 0.78).min(460.0) } else { 120.0 };
        let (rect, resp) = ui.allocate_exact_size(vec2(w, media_h), Sense::click());
        let st = self.pv.get(&Slot::Panel);
        let r = paint_media(ui, rect, &resp, st, fallback, &pal, true);
        if resp.clicked() {
            actions.push(Action::OpenPath(path.clone()));
        }
        resp.on_hover_text(if st.is_some_and(|s| !s.frames.is_empty()) { "Mueve el ratón para recorrer el vídeo; clic para reproducirlo" } else { "Clic para abrir" });
        let _ = r;
        ui.add_space(14.0);

        // Clase y tamaño en versalitas, como la fecha en Reeder.
        let kind = kind_name(&self.type_names, is_dir, &ext);
        let mut line = kind.to_uppercase();
        if !is_dir {
            line.push_str(&format!(" · {}", format::size_human(e.size)));
        }
        ui.label(RichText::new(line).font(semibold(10.5)).color(pal.text3));
        ui.add_space(2.0);
        ui.add(egui::Label::new(RichText::new(&*e.name).font(semibold(20.0)).color(pal.text)).wrap());
        let tagv = self.tags.get(&path).to_vec();
        if !tagv.is_empty() {
            let (r, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover());
            draw_tag_dots(ui.painter(), pos2(r.left() - 4.0, r.center().y), &tagv, &self.settings.tags, pal.preview_bg);
            ui.label(RichText::new(tagv.iter().filter_map(|&k| self.settings.tags.get(k as usize)).map(|d| d.name.clone()).collect::<Vec<_>>().join(", ")).font(body(11.5)).color(pal.text2));
        }
        ui.add_space(10.0);

        // Botones.
        ui.horizontal(|ui| {
            if mac_button(ui, &pal, "Abrir", true).clicked() {
                actions.push(Action::OpenPath(path.clone()));
            }
            if !is_dir && mac_button(ui, &pal, "Abrir con…", false).clicked() {
                actions.push(Action::OpenWith(path.clone()));
            }
            if search && mac_button(ui, &pal, "Mostrar", false).on_hover_text("Ir a la carpeta donde está").clicked() {
                actions.push(Action::OpenLocation(path.clone()));
            }
        });
        ui.add_space(16.0);

        // Texto del archivo.
        if let Some((text, ext)) = self.pv.get(&Slot::Panel).and_then(|s| Some((s.text.clone()?, ext_of_path(&s.path)))) {
            egui::Frame::new().fill(pal.bg).stroke(Stroke::new(1.0, pal.sep)).corner_radius(8).inner_margin(Margin::same(10)).show(ui, |ui| {
                egui::ScrollArea::both().id_salt("texto-previa").max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
                    selectable_text(ui, &text, 11.0, &pal, &ext);
                });
            });
            ui.add_space(16.0);
        }

        // Información.
        ui.label(RichText::new("Información").font(semibold(12.5)).color(pal.text));
        ui.add_space(2.0);
        ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, pal.sep));
        ui.add_space(6.0);
        let mut rows: Vec<(String, String)> = Vec::new();
        rows.push(("Clase".into(), kind));
        if !is_dir {
            rows.push(("Tamaño".into(), format!("{} ({} bytes)", format::size_human(e.size), format::group_thousands(e.size))));
        }
        if let Some(st) = self.pv.get(&Slot::Panel) {
            for (k, v) in &st.props {
                if k != "Duración" || st.duration_ms.is_none() {
                    rows.push((k.clone(), v.clone()));
                }
            }
            if let Some(ms) = st.duration_ms {
                rows.push(("Duración".into(), duration_text(ms)));
            }
        }
        rows.insert(rows.iter().position(|(k, _)| k == "Creado").map_or(rows.len().min(2), |p| p + 1), ("Modificado".into(), format::date(e.modified)));
        let place = parent.as_deref().map(|p| p.display().to_string()).unwrap_or_else(|| self.tab().path.display().to_string());
        rows.push(("Dónde".into(), place));
        egui::Grid::new("info-previa").num_columns(2).spacing(vec2(12.0, 5.0)).min_col_width(70.0).show(ui, |ui| {
            for (k, v) in rows {
                ui.label(RichText::new(k).font(body(11.5)).color(pal.text2));
                ui.add(egui::Label::new(RichText::new(v).font(body(11.5)).color(pal.text)).wrap());
                ui.end_row();
            }
        });
        if self.pv.get(&Slot::Panel).is_some_and(|s| s.loading) {
            ui.add_space(6.0);
            ui.add(egui::Spinner::new().size(12.0).color(pal.text3));
        }
    }

    // --- Vista rápida (Espacio) ---

    pub(super) fn quick_look(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if !self.quicklook {
            return;
        }
        let Some((path, is_dir)) = self.preview_target() else { return };
        let pal = self.pal.clone();
        let screen = ctx.content_rect();
        let pair = self.look_pair();
        let fname = |p: &std::path::Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string());
        let name = match &pair {
            Some((a, b)) => format!("{}  ↔  {}", fname(a), fname(b)),
            None => fname(&path),
        };
        let pair_fallbacks = pair.as_ref().map(|(a, b)| {
            [a, b].map(|p| {
                let n = fname(p);
                let k = IconKey::for_entry(p.parent().unwrap_or(p), &n, false, &crate::core::entry::ext_of(&n));
                let s = matches!(k, IconKey::Ext(_)).then(|| p.to_path_buf());
                self.icon_large(k, s)
            })
        });
        let ext = crate::core::entry::ext_of(&name);
        let key = IconKey::for_entry(path.parent().unwrap_or(&path), &name, is_dir, &ext);
        let sample = matches!(key, IconKey::Ext(_)).then(|| path.clone());
        let fallback = self.icon_large(key, sample);
        let mut close = false;
        egui::Area::new(Id::unique("vista-rapida")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let bg = ui.allocate_rect(screen, Sense::click());
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(if pal.dark { 170 } else { 120 }));
            let card = screen.shrink2(vec2((screen.width() * 0.07).max(30.0), (screen.height() * 0.06).max(24.0)));
            let fill = ui.visuals().window_fill;
            ui.painter().add(egui::epaint::Shadow { offset: [0, 12], blur: 40, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(card, 14));
            ui.painter().rect(card, 14.0, fill, Stroke::new(1.0, pal.sep), StrokeKind::Inside);
            let _ = ui.interact(card, Id::unique("tarjeta-rapida"), Sense::click());

            // Cabecera: cerrar, nombre y "Abrir".
            let head = Rect::from_min_size(card.min, vec2(card.width(), 44.0));
            ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, pal.sep));
            let c = pos2(head.left() + 22.0, head.center().y);
            let cr = ui.interact(Rect::from_center_size(c, vec2(16.0, 16.0)), Id::unique("cerrar-rapida"), Sense::click());
            ui.painter().circle_filled(c, 6.5, Color32::from_rgb(255, 95, 87));
            if cr.hovered() {
                let s = Stroke::new(1.3, Color32::from_black_alpha(150));
                ui.painter().line_segment([c + vec2(-2.5, -2.5), c + vec2(2.5, 2.5)], s);
                ui.painter().line_segment([c + vec2(2.5, -2.5), c + vec2(-2.5, 2.5)], s);
            }
            if cr.clicked() {
                close = true;
            }
            let g = galley_trunc(ui.painter(), &name, semibold(13.0), pal.text, head.width() - 260.0);
            ui.painter().galley(head.center() - g.size() / 2.0, g, pal.text);
            let br = Rect::from_min_size(pos2(head.right() - 96.0, head.center().y - 13.0), vec2(80.0, 26.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(br));
            if mac_button(&mut child, &pal, "Abrir", true).clicked() {
                actions.push(Action::OpenPath(path.clone()));
                close = true;
            }

            // Cuerpo.
            let body_rect = Rect::from_min_max(pos2(card.left() + 18.0, head.bottom() + 14.0), pos2(card.right() - 18.0, card.bottom() - 30.0));
            if let Some((a, b)) = &pair {
                self.look_compare(ui, body_rect, a, b, pair_fallbacks.unwrap_or([None, None]));
            } else if !is_dir && super::look::playable(&path) && self.look_player(ui, body_rect, &path, fallback) {
                // El reproductor ya dibujó lo suyo.
            } else if let Some((text, ext)) = self.pv.get(&Slot::Look).and_then(|s| Some((s.text.clone()?, ext_of_path(&s.path)))) {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body_rect));
                egui::ScrollArea::both().id_salt("texto-rapida").auto_shrink(false).show(&mut child, |ui| {
                    selectable_text(ui, &text, 13.0, &pal, &ext);
                });
            } else {
                let st = self.pv.get(&Slot::Look);
                let resp = ui.interact(body_rect, Id::unique("medio-rapida"), Sense::click());
                paint_media(ui, body_rect, &resp, st, fallback, &pal, true);
                if resp.double_clicked() {
                    actions.push(Action::OpenPath(path.clone()));
                }
            }
            let hint = if pair.is_some() {
                "Comparando los dos elegidos · Espacio o Esc para cerrar"
            } else if self.player.is_some() {
                "K reproducir o pausar · ← → para pasar de archivo · Espacio o Esc para cerrar"
            } else {
                "← → para pasar de archivo · Espacio o Esc para cerrar"
            };
            ui.painter().text(pos2(card.center().x, card.bottom() - 15.0), Align2::CENTER_CENTER, hint, body(11.0), pal.text3);
            if bg.clicked() && !card.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default())) {
                close = true;
            }
        });
        if close {
            self.quicklook = false;
        }
    }
}

/// Texto de un archivo que se puede seleccionar y copiar (Ctrl+C), sin poder cambiarlo.
fn selectable_text(ui: &mut Ui, text: &str, size: f32, pal: &super::ui::Palette, ext: &str) {
    let mut s: &str = text;
    if let Some(lang) = super::highlight::lang_of(ext) {
        let (dark, color) = (pal.dark, pal.text);
        let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
            let mut job = super::highlight::cached(ui.ctx(), buf.as_str(), lang, dark, size, color);
            job.wrap.max_width = wrap;
            ui.ctx().fonts_mut(|f| f.layout_job(job))
        };
        ui.add(egui::TextEdit::multiline(&mut s).font(egui::FontId::monospace(size)).frame(egui::Frame::NONE).desired_width(f32::INFINITY).code_editor().layouter(&mut layouter));
        return;
    }
    ui.add(
        egui::TextEdit::multiline(&mut s)
            .font(egui::FontId::monospace(size))
            .text_color(pal.text)
            .frame(egui::Frame::NONE)
            .desired_width(f32::INFINITY)
            .code_editor(),
    );
}

/// Dibuja la imagen o el vídeo de una vista previa ajustado a `rect`. Con vídeo: al pasar el
/// ratón se recorre (la posición horizontal elige el fotograma); si no, avanza solo.
pub(super) fn paint_media(ui: &mut Ui, rect: Rect, resp: &egui::Response, st: Option<&PvState>, fallback: Option<TextureId>, pal: &super::ui::Palette, animate: bool) -> Rect {
    if let Some(s) = st
        && s.pages.iter().any(|p| p.is_some())
    {
        return paint_pages(ui, rect, s, pal);
    }
    let model = st.is_some_and(|s| crate::win::model3d::is_model(&ext_of_path(&s.path)));
    let frames: Vec<(usize, &egui::TextureHandle)> = st.map(|s| s.frames.iter().enumerate().filter_map(|(k, f)| f.as_ref().map(|f| (k, f))).collect()).unwrap_or_default();
    let total = st.map_or(0, |s| s.frames.len());
    let (tex, pos): (Option<&egui::TextureHandle>, Option<usize>) = if !frames.is_empty() {
        let want = match resp.hover_pos() {
            Some(p) if rect.width() > 0.0 => (((p.x - rect.left()) / rect.width()).clamp(0.0, 0.999) * total as f32) as usize,
            _ if animate => {
                let since = st.map_or(0.0, |s| s.since.elapsed().as_secs_f32());
                // Un modelo 3D gira seguido; un vídeo pasa de escena en escena.
                ((since / if model { 0.12 } else { 0.8 }) as usize) % total.max(1)
            }
            _ => 0,
        };
        // El fotograma cargado más cercano al que toca.
        let best = frames.iter().min_by_key(|(k, _)| (*k as isize - want as isize).unsigned_abs()).unwrap();
        (Some(best.1), Some(best.0))
    } else {
        (st.and_then(|s| s.image.as_ref()), None)
    };
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    match tex {
        Some(t) => {
            let sz = t.resolution_vec2();
            let room = vec2(rect.width(), rect.height() - if pos.is_some() { 22.0 } else { 0.0 });
            let scale = (room.x / sz.x).min(room.y / sz.y).min(if pos.is_some() { 4.0 } else { 1.0 });
            let ir = Rect::from_center_size(pos2(rect.center().x, rect.top() + room.y / 2.0), sz * scale);
            ui.painter().image(t.id(), ir, uv, Color32::WHITE);
            if model {
                if animate && !resp.hovered() {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
                }
            } else {
                ui.painter().rect_stroke(ir, CornerRadius::same(2), Stroke::new(1.0, pal.sep), StrokeKind::Outside);
            }
            if let (Some(k), Some(s)) = (pos, st)
                && !model
            {
                // Barra de posición y tiempo, como la de un reproductor.
                let bar = Rect::from_min_size(pos2(ir.left(), ir.bottom() + 8.0), vec2(ir.width(), 3.0));
                ui.painter().rect_filled(bar, 1.5, pal.sep);
                let frac = (k as f32 + 0.5) / total.max(1) as f32;
                ui.painter().rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * frac, 3.0)), 1.5, pal.accent);
                if let Some(ms) = s.duration_ms {
                    let at = (ms as f32 * (0.05 + 0.9 * k as f32 / total.max(1) as f32)) as u64;
                    let txt = format!("{} / {}", duration_text(at), duration_text(ms));
                    ui.painter().text(pos2(bar.right(), bar.bottom() + 9.0), Align2::RIGHT_CENTER, txt, body(10.5), pal.text3);
                }
                if !resp.hovered() {
                    // Botón de reproducir encima.
                    let c = ir.center();
                    ui.painter().circle_filled(c, 20.0, Color32::from_black_alpha(110));
                    ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-6.0, -9.0), c + vec2(10.0, 0.0), c + vec2(-6.0, 9.0)], Color32::WHITE, Stroke::NONE));
                }
            }
            ir
        }
        None => {
            let ir = Rect::from_center_size(rect.center(), vec2(BIG * 1.5, BIG * 1.5));
            if let Some(f) = fallback {
                ui.painter().image(f, ir, uv, Color32::WHITE);
            }
            if st.is_some_and(|s| s.loading) {
                egui::Spinner::new().size(14.0).color(pal.text3).paint_at(ui, Rect::from_center_size(ir.right_bottom(), vec2(14.0, 14.0)));
            }
            ir
        }
    }
}

/// Un PDF: la página actual con «‹ Página 2 de 14 ›» debajo (también RePág/AvPág y la rueda
/// con Ctrl).
fn paint_pages(ui: &mut Ui, rect: Rect, st: &PvState, pal: &super::ui::Palette) -> Rect {
    let id = Id::unique(("página pdf", st.path.as_path()));
    let total = st.pages.len();
    let mut cur: usize = ui.data(|d| d.get_temp(id).unwrap_or(0)).min(total.saturating_sub(1));
    let room = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - 30.0));
    let hovered = ui.rect_contains_pointer(rect);
    let (pgup, pgdn, wheel) = ui.input(|i| (i.key_pressed(egui::Key::PageUp), i.key_pressed(egui::Key::PageDown), if hovered && i.modifiers.command { i.smooth_scroll_delta.y } else { 0.0 }));
    if pgup || wheel > 0.5 {
        cur = cur.saturating_sub(1);
    }
    if pgdn || wheel < -0.5 {
        cur = (cur + 1).min(total - 1);
    }
    // La página pedida, o la más cercana que ya llegó.
    let shown = (0..total).filter(|k| st.pages[*k].is_some()).min_by_key(|k| (*k as isize - cur as isize).unsigned_abs()).unwrap_or(0);
    let t = st.pages[shown].as_ref().unwrap();
    let sz = t.resolution_vec2();
    let scale = (room.width() / sz.x).min(room.height() / sz.y).min(1.0);
    let ir = Rect::from_center_size(room.center(), sz * scale);
    ui.painter().image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    ui.painter().rect_stroke(ir, CornerRadius::same(2), Stroke::new(1.0, pal.sep), StrokeKind::Outside);
    // Navegación.
    let bar = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 13.0), vec2(200.0, 24.0));
    let mut b = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Center)));
    b.spacing_mut().item_spacing.x = 8.0;
    if b.add_enabled(cur > 0, egui::Button::new("‹").small()).on_hover_text("Página anterior (RePág)").clicked() {
        cur -= 1;
    }
    b.label(RichText::new(format!("Página {} de {}", cur + 1, total)).font(body(11.0)).color(pal.text2));
    if b.add_enabled(cur + 1 < total, egui::Button::new("›").small()).on_hover_text("Página siguiente (AvPág)").clicked() {
        cur += 1;
    }
    ui.data_mut(|d| d.insert_temp(id, cur));
    ir
}

fn duration_text(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// Fotograma del vídeo bajo el ratón que toca ahora (avanza solo, 2,5 por segundo).
pub(super) fn hover_frame(st: &PvState) -> Option<(&egui::TextureHandle, f32)> {
    let loaded: Vec<(usize, &egui::TextureHandle)> = st.frames.iter().enumerate().filter_map(|(k, f)| f.as_ref().map(|f| (k, f))).collect();
    if loaded.is_empty() {
        return None;
    }
    let k = (st.since.elapsed().as_secs_f32() * 2.5) as usize % loaded.len();
    let (idx, t) = loaded[k];
    Some((t, (idx as f32 + 1.0) / st.frames.len().max(1) as f32))
}

fn ext_of_path(p: &std::path::Path) -> String {
    crate::core::entry::ext_of(&p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}
