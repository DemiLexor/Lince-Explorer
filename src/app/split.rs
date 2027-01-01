//! Vista doble (Ctrl+D o F6 para cambiar de lado): dos pestañas una al lado de la otra, como los
//! gestores de dos paneles. Cada lado es una pestaña normal; el que tiene el foco es la pestaña
//! activa (la barra de herramientas, el panel de vista previa y el teclado trabajan sobre él).
//! Arrastrar de un lado al otro mueve (en la misma unidad) o copia (entre unidades).

use std::path::{Path, PathBuf};

use egui::{self, Rect, Sense, Ui, pos2, vec2};

use super::ui::{body, galley_trunc, semibold};
use super::{Action, ExplorerApp};
use crate::settings::ViewMode;

const HEAD_H: f32 = 26.0;

impl ExplorerApp {
    pub(super) fn toggle_split(&mut self) {
        if self.split.take().is_some() {
            return;
        }
        let here = self.tab().id;
        // El otro lado: la pestaña siguiente si la hay; si no, una nueva en la misma carpeta.
        let other = if self.tabs.len() > 1 {
            self.tabs[(self.active + 1) % self.tabs.len()].id
        } else {
            let p = self.tab().path.clone();
            let i = self.add_tab(p);
            self.load(i);
            self.tabs[i].id
        };
        self.split = Some([here, other]);
        self.split_focus = 0;
    }

    fn tab_index(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    /// La zona central: una lista o dos.
    pub(super) fn central(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        // Si se cerró una de las dos pestañas, se vuelve a la vista sencilla; si se eligió otra
        // pestaña desde la barra, ocupa el lado con el foco.
        if let Some(mut pair) = self.split {
            let active_id = self.tab().id;
            if !pair.contains(&active_id) {
                pair[self.split_focus] = active_id;
            }
            if pair[0] == pair[1] || self.tab_index(pair[0]).is_none() || self.tab_index(pair[1]).is_none() {
                self.split = None;
            } else {
                self.split = Some(pair);
                self.split_focus = if pair[0] == active_id { 0 } else { 1 };
            }
        }
        let Some(pair) = self.split else {
            self.split_rects = None;
            self.view(ui, actions);
            return;
        };
        let mut full = ui.max_rect();
        self.refresh_compare();
        if self.compare.is_some() {
            let bar = Rect::from_min_size(full.min, vec2(full.width(), 30.0));
            self.compare_bar(ui, bar);
            full.min.y = bar.bottom();
        }
        let mid = (full.left() + full.width() / 2.0).round();
        let rects = [Rect::from_min_max(full.min, pos2(mid, full.bottom())), Rect::from_min_max(pos2(mid + 1.0, full.top()), full.max)];
        self.split_rects = Some([(pair[0], rects[0]), (pair[1], rects[1])]);
        ui.painter().rect_filled(Rect::from_min_max(pos2(mid, full.top()), pos2(mid + 1.0, full.bottom())), 0.0, self.pal.sep);

        // Un clic en un lado le da el foco antes de dibujarlo, para que lo que haga vaya a él.
        if let Some(pos) = ui.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None })
            && let Some(k) = rects.iter().position(|r| r.contains(pos))
            && k != self.split_focus
        {
            self.split_focus = k;
            if let Some(i) = self.tab_index(pair[k]) {
                self.active = i;
                self.rename = None;
            }
        }
        let focus_idx = self.active;
        let mut cols = self.grid_cols;
        // El vídeo bajo el ratón puede estar en cualquiera de los dos lados.
        self.split_hover = Some(None);
        for (k, rect) in rects.iter().enumerate() {
            let Some(i) = self.tab_index(pair[k]) else { continue };
            let focused = k == self.split_focus;
            let pal = self.pal.clone();
            // Cabecera del lado: el nombre de la carpeta, subrayado en azul el que tiene el foco.
            let head = Rect::from_min_size(rect.min, vec2(rect.width(), HEAD_H));
            let hr = ui.interact(head, egui::Id::unique(("lado", pair[k])), Sense::click());
            let p = ui.painter();
            p.rect_filled(head, 0.0, pal.tabs_bg);
            let t = &self.tabs[i];
            let title = self.title_of(t);
            let font = if focused { semibold(12.0) } else { body(12.0) };
            let color = if focused { pal.text } else { pal.text2 };
            let g = galley_trunc(p, &title, font, color, head.width() - 24.0);
            p.galley(pos2(head.center().x - g.size().x / 2.0, head.center().y - g.size().y / 2.0), g, color);
            if focused {
                p.rect_filled(Rect::from_min_max(pos2(head.left(), head.bottom() - 2.0), head.max), 0.0, pal.accent);
            } else {
                p.rect_filled(Rect::from_min_max(pos2(head.left(), head.bottom() - 1.0), head.max), 0.0, pal.sep);
            }
            let _ = hr.on_hover_text(t.path.display().to_string());

            let body_rect = Rect::from_min_max(pos2(rect.left(), head.bottom()), rect.max);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body_rect).id_salt(("panel", pair[k])));
            child.set_clip_rect(body_rect);
            // Cada lado se dibuja como si fuera la pestaña activa; las acciones solo se guardan
            // del lado con el foco (el otro solo puede recibir el clic que le da el foco).
            self.active = i;
            let mut local = Vec::new();
            self.view(&mut child, &mut local);
            if focused {
                actions.extend(local);
                cols = self.grid_cols;
            }
        }
        self.active = focus_idx;
        self.grid_cols = cols;
        let hover = self.split_hover.take().flatten();
        self.update_hover(hover);
    }

    fn view(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        match self.tab().mode {
            super::tab::Mode::Computer => {
                self.computer_view(ui, actions);
                return;
            }
            super::tab::Mode::Trash => {
                let rest = self.trash_bar(ui, actions);
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rest).id_salt("papelera"));
                child.set_clip_rect(rest);
                self.list_view(&mut child, actions);
                return;
            }
            _ => {}
        }
        self.list_view(ui, actions);
    }

    fn list_view(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        self.folder_bg = self.paint_folder_background(ui);
        if self.showing_disk_map() {
            self.disk_view(ui, actions);
            return;
        }
        if self.showing_dupes() {
            self.dupes_view(ui, actions);
            return;
        }
        let area = ui.max_rect();
        match self.tab().view_mode {
            ViewMode::List => self.file_list(ui, actions),
            ViewMode::Icons => self.file_grid(ui, actions),
            ViewMode::Columns => self.file_columns(ui, actions),
            ViewMode::Gallery => self.file_gallery(ui, actions),
        }
        self.loading_notice(ui, area);
    }

    /// Mientras se busca o se carga y aún no hay nada que enseñar: qué se está haciendo, dónde y
    /// desde cuándo (una unidad USB dormida o de red puede tardar en contestar).
    fn loading_notice(&self, ui: &Ui, area: Rect) {
        let t = self.tab();
        if !t.loading || !t.view.is_empty() {
            return;
        }
        let secs = t.started.elapsed().as_secs_f32();
        // Cargar una carpeta casi siempre es instantáneo: el aviso solo si tarda.
        if !t.is_search() && secs < 0.5 {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        let pal = &self.pal;
        let place = |p: &Path| {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string());
            match self.drives.iter().find(|d| d.root == p) {
                Some(d) => d.display_name(),
                None => name,
            }
        };
        let (title, detail) = match &t.mode {
            super::tab::Mode::Search { query, everywhere, indexed } => {
                let wher = if *everywhere { "en todo el equipo".to_string() } else { format!("en «{}»", place(&t.path)) };
                let how = if *indexed { "Con el índice: suele ser inmediato." } else { "Recorriendo el disco carpeta por carpeta; los resultados aparecen según se encuentran." };
                (format!("Buscando «{query}» {wher}…"), how)
            }
            _ => (format!("Abriendo «{}»…", place(&t.path)), ""),
        };
        let slow = if secs >= 3.0 { "Está tardando: si es un disco USB o de red, puede estar despertándose. Puedes seguir usando Lince o pulsar Esc para cancelar." } else { detail };
        let c = area.center() - vec2(0.0, 40.0);
        let p = ui.painter();
        // Un aro que gira, como el de macOS.
        let a0 = ui.input(|i| i.time) as f32 * 5.0;
        let pts: Vec<egui::Pos2> = (0..=24).map(|k| {
            let a = a0 + k as f32 / 24.0 * std::f32::consts::PI * 1.5;
            c + vec2(a.cos(), a.sin()) * 14.0
        }).collect();
        p.circle_stroke(c, 14.0, egui::Stroke::new(3.0, pal.sep));
        p.add(egui::Shape::line(pts, egui::Stroke::new(3.0, pal.accent)));
        let g = galley_trunc(p, &title, semibold(14.0), pal.text, area.width() - 40.0);
        p.galley(pos2(c.x - g.size().x / 2.0, c.y + 28.0), g, pal.text);
        let mut line = slow.to_string();
        if secs >= 1.0 {
            line = if line.is_empty() { format!("{:.0} s", secs) } else { format!("{line} · {:.0} s", secs) };
        }
        if !line.is_empty() {
            let job = egui::text::LayoutJob::simple(line, body(12.0), pal.text3, (area.width() - 80.0).min(460.0));
            let g = ui.fonts_mut(|f| f.layout_job(job));
            p.galley(pos2(c.x - g.size().x / 2.0, c.y + 52.0), g, pal.text3);
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }

    /// Con la vista doble, el lado bajo el ratón al soltar archivos (y su carpeta).
    pub(super) fn drop_target(&self) -> Option<PathBuf> {
        let rects = self.split_rects?;
        let pos = self.cursor_in_window()?;
        let (id, _) = rects.iter().find(|(_, r)| r.contains(pos))?;
        let t = self.tabs.iter().find(|t| t.id == *id)?;
        (!t.is_search()).then(|| t.path.clone())
    }

    /// Dónde está el ratón ahora mismo, en puntos de la ventana. (Durante un arrastre de OLE la
    /// ventana no recibe movimientos, así que se pregunta a Windows.)
    pub(super) fn cursor_in_window(&self) -> Option<egui::Pos2> {
        use windows::Win32::Foundation::{HWND, POINT};
        use windows::Win32::Graphics::Gdi::ScreenToClient;
        use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let h = self.hwnd?;
        let mut pt = POINT::default();
        unsafe {
            GetCursorPos(&mut pt).ok()?;
            if !ScreenToClient(HWND(h as *mut _), &mut pt).as_bool() {
                return None;
            }
        }
        let ppp = self.ctx.pixels_per_point();
        Some(pos2(pt.x as f32 / ppp, pt.y as f32 / ppp))
    }

    /// Copia o mueve lo soltado a `target`: en la misma unidad se mueve, como en el Explorador.
    pub(super) fn drop_into(&mut self, files: Vec<PathBuf>, target: PathBuf) {
        let drive = |p: &Path| p.components().next().map(|c| c.as_os_str().to_string_lossy().to_lowercase());
        let same_drive = files.iter().all(|f| drive(f) == drive(&target));
        if files.iter().any(|f| f.parent() == Some(target.as_path()) || target.starts_with(f)) {
            return; // Soltado en su propia carpeta (o dentro de sí mismo).
        }
        if self.add_to_archive(files.clone(), &target) {
            return;
        }
        let kind = if same_drive { crate::ops::Kind::Move } else { crate::ops::Kind::Copy };
        self.ops.push(kind, files, target);
        self.ops_open = true;
    }
}
