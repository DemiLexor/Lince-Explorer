//! Arrastrar dentro de la ventana: lo seleccionado se lleva a una carpeta de la lista, de la barra
//! lateral, de la ruta o de una pestaña, y se suelta ahí (se mueve en la misma unidad y se copia
//! entre unidades, como en el Explorador; Ctrl copia siempre y Mayús mueve siempre). Si el ratón
//! sale de la ventana, el arrastre pasa a ser de Windows y se puede soltar en otra aplicación.
//!
//! También el clic lento sobre el nombre de lo que ya está seleccionado, para cambiarle el nombre.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{self, Color32, CursorIcon, Id, Pos2, Rect, Stroke, StrokeKind, Ui, pos2, vec2};

use super::ui::{body, galley_trunc, semibold};
use super::{Action, ExplorerApp};

/// Dónde se puede soltar.
#[derive(Clone, PartialEq, Debug)]
pub enum DropTo {
    Folder(PathBuf),
    Trash,
}

thread_local! {
    /// Las zonas donde se puede soltar, tal como se dibujaron en este fotograma.
    static ZONES: RefCell<Vec<(Rect, DropTo)>> = const { RefCell::new(Vec::new()) };
}

/// Un arrastre que todavía no ha salido de la ventana.
pub struct InDrag {
    pub paths: Vec<PathBuf>,
}

/// Cuánto esperar tras el clic sobre el nombre antes de editarlo: algo más que un doble clic.
fn slow_click_delay() -> Duration {
    let ms = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime() };
    Duration::from_millis(u64::from(ms.clamp(200, 900)) + 60)
}

pub(super) fn begin_frame() {
    ZONES.with(|z| z.borrow_mut().clear());
}

/// Una carpeta dibujada en `rect` (recortada a lo que se ve) acepta lo que se suelte encima.
pub(super) fn folder(ui: &Ui, rect: Rect, path: PathBuf) {
    push(ui, rect, DropTo::Folder(path));
}

pub(super) fn trash(ui: &Ui, rect: Rect) {
    push(ui, rect, DropTo::Trash);
}

fn push(ui: &Ui, rect: Rect, to: DropTo) {
    let r = rect.intersect(ui.clip_rect());
    if r.is_positive() {
        ZONES.with(|z| z.borrow_mut().push((r, to)));
    }
}

fn zone_at(pos: Pos2) -> Option<(Rect, DropTo)> {
    ZONES.with(|z| z.borrow().iter().rev().find(|(r, _)| r.contains(pos)).cloned())
}

fn key_down(vk: u16) -> bool {
    unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(i32::from(vk)) as u16 & 0x8000 != 0 }
}

/// El botón principal sigue apretado (el izquierdo, o el derecho si están cambiados).
fn primary_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LBUTTON, VK_RBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    key_down(if swapped { VK_RBUTTON.0 } else { VK_LBUTTON.0 })
}

/// Mover o copiar `files` a `target`: mover en la misma unidad, copiar entre unidades; con Ctrl
/// siempre copia y con Mayús siempre mueve.
pub(super) fn drop_kind(files: &[PathBuf], target: &Path) -> crate::ops::Kind {
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_SHIFT};
    if key_down(VK_CONTROL.0) {
        return crate::ops::Kind::Copy;
    }
    if key_down(VK_SHIFT.0) {
        return crate::ops::Kind::Move;
    }
    let drive = |p: &Path| p.components().next().map(|c| c.as_os_str().to_string_lossy().to_lowercase());
    if files.iter().all(|f| drive(f) == drive(target)) { crate::ops::Kind::Move } else { crate::ops::Kind::Copy }
}

/// Soltar ahí no tiene sentido: es su propia carpeta, o una carpeta dentro de lo arrastrado.
pub(super) fn pointless(files: &[PathBuf], target: &Path) -> bool {
    files.iter().any(|f| f.parent() == Some(target) || target.starts_with(f))
}

impl ExplorerApp {
    /// La carpeta (de la lista, la barra lateral, la ruta o una pestaña) que hay bajo el ratón,
    /// para lo que llega soltado desde otra aplicación.
    pub(super) fn folder_under_cursor(&self) -> Option<PathBuf> {
        match zone_at(self.cursor_in_window()?)? {
            (_, DropTo::Folder(dir)) => Some(dir),
            _ => None,
        }
    }

    /// Empieza a arrastrar lo seleccionado (el elemento `i` se selecciona si no lo estaba).
    pub(super) fn start_drag(&mut self, paths: Vec<PathBuf>) {
        self.rename_click = None;
        if !paths.is_empty() {
            self.in_drag = Some(InDrag { paths });
        }
    }

    /// Lo que pasa con el arrastre en cada fotograma, después de dibujar todo.
    pub(super) fn drag_frame(&mut self, ctx: &egui::Context) {
        if self.in_drag.is_none() {
            // Archivos de otra aplicación pasando por encima: se marca la carpeta de debajo.
            if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
                if let Some(pos) = self.cursor_in_window()
                    && let Some((r, DropTo::Folder(_))) = zone_at(pos)
                {
                    paint_hot(ctx, r, self.pal.accent);
                }
                ctx.request_repaint_after(Duration::from_millis(40));
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.in_drag = None;
            return;
        }
        // En las capturas de demostración, el «ratón» está sobre la carpeta pedida y no se suelta.
        let demo = self.demo_drag.as_ref().map(|name| {
            ZONES.with(|z| {
                z.borrow().iter().find_map(|(r, to)| match to {
                    DropTo::Folder(p) if p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name)) => Some(r.center()),
                    _ => None,
                })
            })
        });
        let (pos, down) = match demo {
            Some(p) => (p, true),
            None => (self.cursor_in_window(), primary_down()),
        };
        let inside = demo.is_some() || pos.is_some_and(|p| ctx.content_rect().shrink(2.0).contains(p)) && self.over_own_window();
        if down && !inside {
            // Sale de la ventana: a partir de aquí arrastra Windows (a otra app o al escritorio).
            let Some(d) = self.in_drag.take() else { return };
            let parent = d.paths[0].parent().map(Path::to_path_buf);
            if d.paths.iter().all(|p| p.parent().map(Path::to_path_buf) == parent) {
                crate::win::shellmenu::drag_out(&d.paths);
            } else {
                crate::win::shellmenu::drag_out_any(&d.paths);
            }
            self.drag_echo = Some((d.paths, Instant::now()));
            return;
        }
        let target = pos.and_then(|p| self.drop_at(p));
        if !down {
            let Some(d) = self.in_drag.take() else { return };
            match target {
                Some((_, DropTo::Folder(dir))) => self.drop_into(d.paths, dir),
                Some((_, DropTo::Trash)) => self.recycle_paths(d.paths),
                None => {
                    if pos.is_some() {
                        self.drop_on_shelf(&d.paths);
                    }
                }
            }
            return;
        }

        // Sigue arrastrando: la carpeta de debajo se ilumina y junto al puntero va qué se hará.
        let d = self.in_drag.as_ref().unwrap();
        let what = if d.paths.len() == 1 {
            d.paths[0].file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        } else {
            format!("{} elementos", d.paths.len())
        };
        let hint = match &target {
            Some((r, DropTo::Folder(dir))) => {
                paint_hot(ctx, *r, self.pal.accent);
                let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| dir.display().to_string());
                let copy = drop_kind(&d.paths, dir) == crate::ops::Kind::Copy;
                ctx.set_cursor_icon(if copy { CursorIcon::Copy } else { CursorIcon::Grabbing });
                Some(format!("{} a «{name}»", if copy { "Copiar" } else { "Mover" }))
            }
            Some((r, DropTo::Trash)) => {
                paint_hot(ctx, *r, self.pal.accent);
                ctx.set_cursor_icon(CursorIcon::Grabbing);
                Some("Enviar a la Papelera".to_string())
            }
            None => {
                ctx.set_cursor_icon(CursorIcon::Grabbing);
                None
            }
        };
        if let Some(p) = pos {
            self.paint_ghost(ctx, p, &what, hint.as_deref());
        }
        ctx.request_repaint();
    }

    /// Lo que hay bajo el ratón es esta ventana (y no otra que la tape).
    fn over_own_window(&self) -> bool {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::UI::WindowsAndMessaging::{GA_ROOT, GetAncestor, GetCursorPos, WindowFromPoint};
        let Some(h) = self.hwnd else { return true };
        unsafe {
            let mut pt = POINT::default();
            if GetCursorPos(&mut pt).is_err() {
                return true;
            }
            let w = WindowFromPoint(pt);
            w.0.is_null() || GetAncestor(w, GA_ROOT).0 as isize == h as isize
        }
    }

    /// La zona de debajo del ratón donde tiene sentido soltar lo que se arrastra.
    fn drop_at(&self, pos: Pos2) -> Option<(Rect, DropTo)> {
        let paths = &self.in_drag.as_ref()?.paths;
        if let Some((r, to)) = zone_at(pos) {
            return match &to {
                DropTo::Folder(dir) if pointless(paths, dir) || paths.iter().any(|p| p == dir) => None,
                DropTo::Folder(dir) if crate::archive::is_inside(dir) && super::archedit::editable_target(dir).is_none() => None,
                _ => Some((r, to)),
            };
        }
        // Sobre el otro lado de la vista doble: su carpeta.
        let dir = self.drop_target()?;
        let r = self.split_rects?.iter().find(|(_, r)| r.contains(pos))?.1;
        (!pointless(paths, &dir)).then_some((r, DropTo::Folder(dir)))
    }

    fn paint_ghost(&self, ctx: &egui::Context, pos: Pos2, what: &str, hint: Option<&str>) {
        let pal = &self.pal;
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::unique("arrastre-fantasma")));
        let g1 = galley_trunc(&p, what, semibold(12.5), pal.text, 260.0);
        let g2 = hint.map(|h| galley_trunc(&p, h, body(12.0), pal.accent, 260.0));
        let w = g1.size().x.max(g2.as_ref().map_or(0.0, |g| g.size().x)) + 20.0;
        let h = 10.0 + g1.size().y + g2.as_ref().map_or(0.0, |g| g.size().y + 2.0) + 10.0;
        let r = Rect::from_min_size(pos + vec2(16.0, 14.0), vec2(w, h));
        p.rect_filled(r.translate(vec2(0.0, 2.0)).expand(1.0), 8.0, Color32::from_black_alpha(40));
        p.rect(r, 8.0, if pal.dark { Color32::from_gray(44) } else { Color32::WHITE }, Stroke::new(1.0, pal.sep), StrokeKind::Inside);
        let y1 = r.top() + 10.0;
        let h1 = g1.size().y;
        p.galley(pos2(r.left() + 10.0, y1), g1, pal.text);
        if let Some(g) = g2 {
            p.galley(pos2(r.left() + 10.0, y1 + h1 + 2.0), g, pal.accent);
        }
    }

    /// Papelera para unas rutas concretas (lo soltado sobre «Papelera»).
    fn recycle_paths(&mut self, paths: Vec<PathBuf>) {
        let t = self.tab_mut();
        let sel: Vec<u32> = t.view.iter().copied().filter(|&i| paths.contains(&t.item_path(i))).collect();
        if sel.len() == paths.len() {
            t.selected = sel.into_iter().collect();
            self.apply(Action::Recycle);
        }
    }

    /// Clic sin modificadores sobre el nombre de lo único seleccionado: tras una pausa (si no
    /// llega un doble clic) se edita el nombre, como en el Finder y el Explorador.
    pub(super) fn slow_click(&mut self, i: u32) {
        let recent_focus = self.focused_at.elapsed() < Duration::from_millis(400);
        if self.rename.is_some() || self.in_drag.is_some() || recent_focus {
            return;
        }
        let t = self.tab();
        if (i as usize) < t.items.len() {
            self.rename_click = Some((t.id, i, t.item_path(i), Instant::now()));
        }
    }

    /// Cada fotograma: si el clic lento ya esperó lo suficiente, empieza a editar el nombre.
    pub(super) fn slow_click_tick(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if focused && !self.was_focused {
            self.focused_at = Instant::now();
            // Al volver a Lince: las carpetas personalizadas que se movieron fuera conservan su estilo.
            super::reconcile_identity(ctx.clone());
        }
        self.was_focused = focused;
        let Some((tab, i, path, at)) = self.rename_click.clone() else { return };
        let wait = slow_click_delay();
        if at.elapsed() < wait {
            ctx.request_repaint_after(wait - at.elapsed());
            return;
        }
        self.rename_click = None;
        let t = self.tab();
        let still = t.id == tab && t.selected.len() == 1 && t.selected.contains(&i) && (i as usize) < t.items.len() && t.item_path(i) == path;
        if still && focused && self.rename.is_none() && !ctx.input(|i| i.pointer.any_down()) {
            self.apply(Action::StartRename);
        }
    }
}

fn paint_hot(ctx: &egui::Context, r: Rect, accent: Color32) {
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::unique("arrastre-destino")));
    p.rect_filled(r, 5.0, accent.gamma_multiply(0.16));
    p.rect_stroke(r.shrink(1.0), 5.0, Stroke::new(2.0, accent), StrokeKind::Inside);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointless_drops() {
        let f = vec![PathBuf::from(r"C:\a\foto.jpg"), PathBuf::from(r"C:\a\docs")];
        assert!(pointless(&f, Path::new(r"C:\a")));
        assert!(pointless(&f, Path::new(r"C:\a\docs\sub")));
        assert!(!pointless(&f, Path::new(r"C:\b")));
        assert!(!pointless(&f, Path::new(r"C:\a\otra")));
    }
}
