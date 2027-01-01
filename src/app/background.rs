//! Segundo plano: al cerrar la ventana el proceso sigue vivo y escondido, así volver a abrir el
//! explorador (doble clic en una carpeta, Win+E, el acceso directo) tarda lo que tarda en
//! mostrarse una ventana, sin arrancar nada. Mientras está escondida suelta las miniaturas y
//! vistas previas y devuelve la memoria al sistema. «Salir» (Ctrl+Q) lo cierra del todo.

use std::time::{Duration, Instant};


use super::ExplorerApp;
use crate::win::icons::IconKey;

#[derive(Default)]
pub(super) struct Bg {
    /// Cerrar de verdad (Ctrl+Q, o con el segundo plano apagado).
    pub quitting: bool,
    /// Se pidió cerrar: se esconde en `logic`.
    pub hide_pending: bool,
    /// Última vez que hubo entrada (ratón, teclado) o trabajo; y si ya se recortó desde entonces.
    last_active: Option<Instant>,
    idle_trimmed: bool,
    /// Escondida desde entonces.
    pub hidden: Option<Instant>,
    /// Se pidió abrir algo estando escondida: se enseña en cuanto esté cargado (o pasado un
    /// momento, si tarda).
    pub reveal: Option<Instant>,
}

impl ExplorerApp {
    /// Desde `App::raw_input_hook`, antes de mirar si hay que cerrar: con el segundo
    /// plano activado se quita la petición (la X, Alt+F4, cerrar desde la barra de tareas) y la
    /// ventana se esconde en vez de cerrarse.
    pub(super) fn intercept_close(&mut self, raw: &mut egui::RawInput) {
        if self.bg.quitting || !self.settings.background || self.hwnd.is_none() {
            return;
        }
        if let Some(v) = raw.viewports.get_mut(&egui::ViewportId::ROOT)
            && v.events.contains(&egui::ViewportEvent::Close)
        {
            v.events.retain(|e| *e != egui::ViewportEvent::Close);
            self.bg.hide_pending = true;
        }
    }

    /// Desde `App::logic`, que se ejecuta también con la ventana tapada o minimizada.
    pub(super) fn background_logic(&mut self) {
        if std::mem::take(&mut self.bg.hide_pending) && let Some(h) = self.hwnd {
            self.save_session();
            // Escondida, las bóvedas se cierran: al volver piden otra vez la contraseña.
            self.lock_all_vaults();
            self.free_for_background();
            crate::win::window::hide(h);
            self.bg.hidden = Some(Instant::now());
            // Un poco después, cuando egui y el controlador gráfico hayan soltado lo suyo.
            std::thread::Builder::new()
                .name("soltar memoria".into())
                .spawn(|| {
                    for wait in [400, 3000] {
                        std::thread::sleep(Duration::from_millis(wait));
                        crate::win::window::trim_memory();
                    }
                })
                .ok();
            return;
        }
        if let Some(t) = self.bg.reveal {
            // Con el primer lote ya basta: enseñar la ventana (~10 ms) va a la par con el resto
            // del listado. Nunca se ve la carpeta anterior.
            let ready = !self.tab().loading || !self.tab().items.is_empty() || t.elapsed() >= Duration::from_millis(250);
            if ready {
                self.bg.reveal = None;
                self.bg.hidden = None;
                crate::trace::mark("enseñar");
                // Pinta la vuelta siguiente y entonces se enseña: nunca se ve la carpeta anterior.
                crate::gfx::show_with_next_frame();
                self.ctx.request_repaint();
            } else {
                self.ctx.request_repaint_after(Duration::from_millis(5));
            }
            return;
        }
        if self.bg.hidden.is_some() && self.hwnd.is_some_and(crate::win::window::is_visible) {
            // Ha vuelto (otra instancia, el atajo global): se recarga lo que se ve.
            self.bg.hidden = None;
            for i in 0..self.tabs.len() {
                if !self.tabs[i].is_search() && self.tabs[i].path.is_dir() {
                    self.load(i);
                }
            }
        }
    }

    /// Abrir algo con la ventana escondida: es como abrir una ventana nueva. La carpeta pedida
    /// sustituye a las pestañas sin fijar (cerrar la ventana las cerró) y las fijadas se ponen al
    /// día; sin carpeta vuelven las de antes.
    pub(super) fn open_from_background(&mut self, p: Option<std::path::PathBuf>) {
        crate::trace::mark("abrir desde segundo plano");
        let keep: Vec<u64> = self.tabs.iter().filter(|t| t.pinned).map(|t| t.id).collect();
        if let Some(p) = p {
            let file = p.is_file() || crate::archive::is_inner_file(&p);
            let dir = if file { p.parent().map(std::path::Path::to_path_buf).unwrap_or(p.clone()) } else { p.clone() };
            self.apply(super::Action::NewTabAt(dir));
            if file && let Some(n) = p.file_name() {
                self.tab_mut().reselect = vec![n.to_string_lossy().into_owned()];
            }
            let new = self.tabs[self.active].id;
            for t in &self.tabs {
                if t.id != new && !t.pinned {
                    t.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            self.tabs.retain(|t| t.id == new || t.pinned);
            self.active = self.tabs.iter().position(|t| t.id == new).unwrap_or(0);
            if self.split.is_some_and(|ids| ids.iter().any(|id| !self.tabs.iter().any(|t| t.id == *id))) {
                self.split = None;
            }
            for i in 0..self.tabs.len() {
                if keep.contains(&self.tabs[i].id) && !self.tabs[i].is_search() && self.tabs[i].path.is_dir() {
                    self.load(i);
                }
            }
        } else {
            for i in 0..self.tabs.len() {
                if !self.tabs[i].is_search() && self.tabs[i].path.is_dir() {
                    self.load(i);
                }
            }
        }
        self.bg.reveal = Some(Instant::now());
        self.ctx.request_repaint();
    }

    /// En reposo (sin tocarla un rato) también se devuelve la memoria que no se está usando: lo
    /// que hace falta para pintar vuelve solo y deprisa. Desde `App::ui`.
    pub(super) fn idle_trim(&mut self, ctx: &egui::Context, busy: bool) {
        let active = busy || ctx.input(|i| !i.events.is_empty() || i.pointer.is_moving() || i.pointer.any_down());
        let now = Instant::now();
        const IDLE: Duration = Duration::from_secs(15);
        if active || self.bg.last_active.is_none() {
            self.bg.last_active = Some(now);
            self.bg.idle_trimmed = false;
            // Sin más fotogramas no se volvería a mirar: uno cuando toque.
            ctx.request_repaint_after(IDLE + Duration::from_millis(50));
            return;
        }
        let since = now - self.bg.last_active.unwrap_or(now);
        if self.bg.idle_trimmed {
            return;
        }
        if since >= IDLE {
            self.bg.idle_trimmed = true;
            std::thread::Builder::new().name("soltar memoria".into()).spawn(crate::win::window::trim_memory).ok();
        } else {
            ctx.request_repaint_after(IDLE - since + Duration::from_millis(50));
        }
    }

    /// Lo que se puede volver a crear en un momento y ocupa memoria.
    fn free_for_background(&mut self) {
        self.icon_cache.retain(|(k, _), _| !matches!(k, IconKey::Thumb(_)));
        self.thumbs = 0;
        self.thumbs_checked = 0;
        self.pv.clear();
        self.quicklook = false;
        self.hover = None;
        self.cols = Default::default();
        self.palette = None;
        self.confirm_delete = None;
        self.rename = None;
    }

    pub(super) fn quit(&mut self) {
        self.lock_all_vaults();
        self.bg.quitting = true;
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}


