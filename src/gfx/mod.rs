//! La ventana y su bucle: winit para los eventos, egui-winit para traducirlos a egui y
//! Direct3D 11 (`d3d`) para pintar. Sustituye a eframe, que en Windows solo ofrece OpenGL o
//! wgpu: los dos tardan cientos de milisegundos en arrancar y ocupan 150-400 MB del controlador.
//!
//! Solo lo que usa el explorador: una ventana, sin ventanas hijas de egui.

mod d3d;
pub use d3d::TRANSLUCENT;

use std::time::{Duration, Instant};

use egui::{ViewportBuilder, ViewportCommand, ViewportId, ViewportInfo};
use egui_winit::ActionRequested;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

/// Lo que hace la aplicación en cada vuelta.
pub trait App {
    /// Antes de cada pasada, con la entrada aún sin usar (p. ej. para quitar el «cerrar»).
    fn raw_input_hook(&mut self, _ctx: &egui::Context, _raw: &mut egui::RawInput) {}
    /// Siempre, también con la ventana escondida o minimizada.
    fn logic(&mut self, _ctx: &egui::Context) {}
    /// Solo con la ventana a la vista.
    fn ui(&mut self, ui: &mut egui::Ui);
    fn on_exit(&mut self) {}
}

/// Lo que recibe quien crea la aplicación.
pub struct CreationContext {
    pub egui_ctx: egui::Context,
    pub hwnd: Option<isize>,
}

// --- El dispositivo de la tarjeta, creado en otro hilo desde el principio de `main`. ---
//
// En esta máquina (NVIDIA GT 1030) crear el dispositivo tarda ~150 ms, con cualquier programa:
// es el controlador cargándose. Mientras, se crea la ventana y la aplicación hace su primera
// pasada. Si la última vez tardó mucho (se recuerda en un archivo), la ventana abre además con
// WARP (Windows dibujando con el procesador, ~10 ms) y la tarjeta toma el relevo al estar lista,
// sin que se note.

type HwResult = Result<d3d::Device, String>;
static HW: std::sync::Mutex<Option<std::sync::mpsc::Receiver<HwResult>>> = std::sync::Mutex::new(None);
static WARP: std::sync::Mutex<Option<std::sync::mpsc::Receiver<HwResult>>> = std::sync::Mutex::new(None);
static WAKE: std::sync::Mutex<Option<Box<dyn Fn() + Send>>> = std::sync::Mutex::new(None);
/// A partir de cuántos ms se abre primero con WARP.
const SLOW_DEVICE_MS: u32 = 60;

fn device_ms_file() -> Option<std::path::PathBuf> {
    Some(crate::settings::cache_dir().join("dispositivo-ms"))
}

fn remembered_ms() -> Option<u32> {
    std::fs::read_to_string(device_ms_file()?).ok()?.trim().parse().ok()
}

fn fast_start() -> bool {
    match std::env::var("EXPLORADOR_ARRANQUE_RAPIDO").ok().as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => remembered_ms().is_some_and(|ms| ms >= SLOW_DEVICE_MS),
    }
}

/// Empieza a crear el dispositivo de la tarjeta (llamar cuanto antes). Con arranque rápido, antes
/// el de WARP: Windows crea los dispositivos de uno en uno, y si no, WARP esperaría a la tarjeta.
pub fn prepare() {
    let (tx, rx) = std::sync::mpsc::channel();
    *HW.lock().unwrap() = Some(rx);
    let fast = fast_start();
    let warp = fast.then(|| {
        let (wtx, wrx) = std::sync::mpsc::channel();
        *WARP.lock().unwrap() = Some(wrx);
        wtx
    });
    let _ = std::thread::Builder::new().name("dispositivo gráfico".into()).spawn(move || {
        if let Some(wtx) = warp {
            let _ = wtx.send(d3d::Device::warp().map_err(|e| e.to_string()));
            crate::trace::mark("d3d: WARP");
        }
        let t = Instant::now();
        let dev = d3d::Device::hardware().map_err(|e| e.to_string());
        let ms = t.elapsed().as_millis() as u32;
        crate::trace::mark("d3d: dispositivo de la tarjeta");
        if let Ok(d) = &dev
            && !d.warp
        {
            d.warm_up();
            crate::trace::mark("d3d: tarjeta calentada");
        }
        let _ = tx.send(dev);
        if let Some(w) = WAKE.lock().unwrap().as_ref() {
            w();
        }
        // Se recuerda si cambió en más de una quinta parte (no se escribe en cada arranque).
        if remembered_ms().is_none_or(|old| ms.abs_diff(old) * 5 > old.max(1))
            && let Some(f) = device_ms_file()
        {
            if let Some(d) = f.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(f, ms.to_string());
        }
    });
}

/// El dispositivo de la tarjeta, esperándolo (`block`) o solo si ya está.
fn hardware(block: bool) -> Option<HwResult> {
    let mut g = HW.lock().unwrap();
    let r = match g.as_ref() {
        None => return block.then(|| d3d::Device::hardware().map_err(|e| e.to_string())),
        Some(rx) if block => rx.recv().ok(),
        Some(rx) => rx.try_recv().ok(),
    };
    if r.is_some() {
        *g = None;
    }
    r
}

/// La aplicación pide enseñar la ventana escondida: se hace en la vuelta siguiente, justo antes de
/// presentar su primer fotograma (con la ventana escondida no se pinta).
static SHOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn show_with_next_frame() {
    SHOW.store(true, std::sync::atomic::Ordering::Relaxed);
}

type Make = Box<dyn FnOnce(&CreationContext) -> Box<dyn App>>;

enum UserEvent {
    Repaint(Instant),
    /// Lectores de pantalla (Narrador, NVDA): AccessKit pide el árbol o una acción.
    Access(egui_winit::accesskit_winit::Event),
}

impl From<egui_winit::accesskit_winit::Event> for UserEvent {
    fn from(e: egui_winit::accesskit_winit::Event) -> Self {
        UserEvent::Access(e)
    }
}

struct Running {
    window: std::sync::Arc<Window>,
    state: egui_winit::State,
    painter: Option<d3d::Painter>,
    /// Lo pintado sin dispositivo aún: lo último dibujado y todas las texturas.
    held: Option<(Vec<egui::epaint::ClippedPrimitive>, f32)>,
    held_textures: egui::TexturesDelta,
    app: Box<dyn App>,
    info: ViewportInfo,
    actions: Vec<ActionRequested>,
    /// Entrada que no consumió ninguna pasada (con la ventana escondida).
    pending: egui::RawInput,
    shown: bool,
    shown_at: Option<Instant>,
    /// Pintada en la última vuelta (al esconderse se suelta lo del controlador).
    painted: bool,
}

struct Runner {
    proxy: winit::event_loop::EventLoopProxy<UserEvent>,
    ctx: egui::Context,
    builder: ViewportBuilder,
    make: Option<Make>,
    start: Instant,
    next: Option<Instant>,
    /// Último fotograma pintado y el tiempo entre refrescos de la pantalla.
    last_paint: Option<Instant>,
    frame_interval: Duration,
    /// Cuándo volver a mirar si ya se puede pasar a la tarjeta (sin pintar por ello).
    next_check: Option<Instant>,
    run: Option<Running>,
    clipboard_shortcuts: bool,
    error: Option<String>,
}

/// Abre la ventana y no vuelve hasta que se cierra.
pub fn run(builder: ViewportBuilder, clipboard_shortcuts: bool, make: impl FnOnce(&CreationContext) -> Box<dyn App> + 'static) -> Result<(), String> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build().map_err(|e| e.to_string())?;
    let proxy = event_loop.create_proxy();
    let ctx = egui::Context::default();
    {
        let proxy = proxy.clone();
        ctx.set_request_repaint_callback(move |info| {
            let _ = proxy.send_event(UserEvent::Repaint(Instant::now() + info.delay));
        });
    }
    {
        let proxy = proxy.clone();
        *WAKE.lock().unwrap() = Some(Box::new(move || {
            let _ = proxy.send_event(UserEvent::Repaint(Instant::now()));
        }));
    }
    let mut r = Runner {
        proxy,
        ctx,
        builder: builder.with_visible(false),
        make: Some(Box::new(make)),
        start: Instant::now(),
        next: None,
        last_paint: None,
        frame_interval: Duration::from_micros(16_667),
        next_check: None,
        run: None,
        clipboard_shortcuts,
        error: None,
    };
    event_loop.run_app(&mut r).map_err(|e| e.to_string())?;
    match r.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn hwnd_of(w: &Window) -> Option<isize> {
    match w.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

impl Runner {
    fn start(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        // Sin el mapa de bits de redirección de GDI: lo pinta todo Direct3D y, con la cadena
        // translúcida, debajo se ve el material de Windows 11 (y no un fondo blanco).
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            egui_winit::apply_monitor_to_window_attributes(egui_winit::create_winit_window_attributes(&self.ctx, self.builder.clone()), &self.builder, el).with_no_redirection_bitmap(true)
        };
        let window = el.create_window(attrs).map_err(|e| e.to_string())?;
        egui_winit::apply_viewport_builder_to_window(&self.ctx, &window, &self.builder);
        // El lince en la barra de tareas y Alt+Tab (64×64 RGBA ya decodificado: sin coste al abrir).
        if let Ok(icon) = winit::window::Icon::from_rgba(include_bytes!("../../assets/icono-64.rgba").to_vec(), 64, 64) {
            use winit::platform::windows::WindowExtWindows;
            window.set_taskbar_icon(Some(icon.clone()));
            window.set_window_icon(Some(icon));
        }
        let window = std::sync::Arc::new(window);
        crate::trace::mark("ventana creada");
        let hwnd = hwnd_of(&window);
        let size: [u32; 2] = window.inner_size().into();
        let warp = WARP.lock().unwrap().take().and_then(|rx| rx.recv().ok()).and_then(Result::ok);
        // Si la tarjeta ya terminó (o no hace falta esperarla), directamente con ella.
        let painter = match hardware(false) {
            Some(Ok(dev)) => Some(d3d::Painter::new(HWND(hwnd.unwrap_or(0) as *mut _), size, dev, false).map_err(|e| format!("Direct3D 11: {e}"))?),
            Some(Err(e)) => return Err(format!("Direct3D 11: {e}")),
            None if warp.is_some() => warp.and_then(|d| d3d::Painter::new(HWND(hwnd.unwrap_or(0) as *mut _), size, d, true).ok()),
            None => None,
        };
        crate::trace::mark(if painter.as_ref().is_some_and(|p| p.warp) { "Direct3D listo (WARP)" } else { "Direct3D: sin dispositivo aún" });
        let mut state = egui_winit::State::new(
            self.ctx.clone(),
            ViewportId::ROOT,
            el,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(8192),
        );
        state.set_clipboard_shortcuts(self.clipboard_shortcuts);
        // Antes de enseñar la ventana (AccessKit lo exige). No cuesta nada hasta que un lector de
        // pantalla lo pide: entonces egui empieza a dar el árbol de la interfaz.
        state.init_accesskit(el, &window, self.proxy.clone());
        let mut info = ViewportInfo::default();
        egui_winit::update_viewport_info(&mut info, &self.ctx, &window, true);
        if let Some(mhz) = window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).filter(|&m| m >= 24_000) {
            self.frame_interval = Duration::from_secs_f64(1000.0 / mhz as f64);
        }
        let make = self.make.take().expect("una sola ventana");
        let app = make(&CreationContext { egui_ctx: self.ctx.clone(), hwnd });
        self.run = Some(Running {
            window,
            state,
            painter,
            held: None,
            held_textures: Default::default(),
            app,
            info,
            actions: Vec::new(),
            pending: Default::default(),
            shown: false,
            shown_at: None,
            painted: false,
        });
        // El primer fotograma ya pintado antes de enseñar la ventana: nada de un fondo vacío.
        self.frame(el);
        if let Some(r) = &mut self.run
            && r.painter.is_none()
        {
            match hardware(true) {
                Some(Ok(dev)) => {
                    let p = d3d::Painter::new(HWND(hwnd.unwrap_or(0) as *mut _), size, dev, false).map_err(|e| format!("Direct3D 11: {e}"))?;
                    r.painter = Some(p);
                    r.paint_held(&self.ctx);
                }
                Some(Err(e)) => return Err(format!("Direct3D 11: {e}")),
                None => return Err("Direct3D 11: sin dispositivo".into()),
            }
        }
        if let Some(r) = &mut self.run {
            // En las capturas de prueba se enseña sin activarla: no le quita el foco (ni las
            // teclas) a lo que se esté usando.
            match hwnd_of(&r.window).filter(|_| std::env::var_os("LINCE_CAPTURAS").is_some()) {
                Some(h) => unsafe {
                    let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(HWND(h as *mut _), windows::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE);
                },
                None => r.window.set_visible(true),
            }
            r.shown = true;
            r.shown_at = Some(Instant::now());
        }
        Ok(())
    }

    fn schedule(&mut self, at: Instant) {
        self.next = Some(self.next.map_or(at, |n| n.min(at)));
    }

    fn exit(&mut self, el: &ActiveEventLoop) {
        if let Some(r) = &mut self.run {
            r.app.on_exit();
        }
        el.exit();
    }

    /// Una vuelta: entrada → aplicación → órdenes a la ventana → pintar.
    fn frame(&mut self, el: &ActiveEventLoop) {
        self.next = None;
        let Some(r) = &mut self.run else { return };
        let ctx = self.ctx.clone();
        egui_winit::update_viewport_info(&mut r.info, &ctx, &r.window, false);
        let show_now = SHOW.swap(false, std::sync::atomic::Ordering::Relaxed);
        let visible = !r.shown || show_now || (r.window.is_visible().unwrap_or(true) && r.window.is_minimized() != Some(true));

        let mut raw = std::mem::take(&mut r.pending);
        let mut new = r.state.take_egui_input(&r.window);
        new.viewports = std::iter::once((ViewportId::ROOT, r.info.clone())).collect();
        r.info.events.clear();
        raw.append(new);
        raw.time = Some(self.start.elapsed().as_secs_f64());
        r.app.raw_input_hook(&ctx, &mut raw);
        let close = raw.viewport().close_requested();

        let (platform, commands, paint) = if visible {
            let app = &mut r.app;
            let mut full = ctx.run_ui(raw, |ui| {
                app.logic(ui.ctx());
                app.ui(ui);
            });
            let vo = full.viewport_output.remove(&ViewportId::ROOT);
            if let Some(vo) = &vo
                && vo.repaint_delay < Duration::from_secs(3600)
            {
                let at = Instant::now() + vo.repaint_delay;
                self.next = Some(self.next.map_or(at, |n| n.min(at)));
            }
            let commands = vo.map(|v| v.commands).unwrap_or_default();
            (full.platform_output, commands, Some((full.shapes, full.pixels_per_point, full.textures_delta)))
        } else {
            let app = &mut r.app;
            let mut out = ctx.run_logic(&raw, |c| app.logic(c));
            r.pending = raw;
            let commands = out.viewport_commands.remove(&ViewportId::ROOT).unwrap_or_default();
            (out.platform_output, commands, None)
        };

        r.state.handle_platform_output_with_event_loop(&r.window, el, platform);
        let cancel = commands.contains(&ViewportCommand::CancelClose);
        egui_winit::process_viewport_commands(&ctx, &mut r.info, commands, &r.window, &mut r.actions);
        if !r.info.events.is_empty() {
            // Un «cerrar» pedido desde dentro llega a la aplicación en la vuelta siguiente.
            self.next = Some(Instant::now());
        }

        if let Some((shapes, ppp, deltas)) = paint {
            let prims = ctx.tessellate(shapes, ppp);
            r.held_textures.append(deltas);
            r.held = Some((prims, ppp));
            if show_now && let Some(h) = hwnd_of(&r.window) {
                crate::win::window::show(h);
                crate::trace::mark("enseñada");
            }
            r.paint_held(&ctx);
            self.last_paint = Some(Instant::now());
            if show_now {
                crate::trace::mark("pintada");
            }
        } else if std::mem::take(&mut r.painted)
            && let Some(p) = &mut r.painter
        {
            p.trim();
        }
        for a in r.actions.drain(..) {
            match a {
                ActionRequested::Cut => r.state.egui_input_mut().events.push(egui::Event::Cut),
                ActionRequested::Copy => r.state.egui_input_mut().events.push(egui::Event::Copy),
                ActionRequested::Paste => {
                    if let Some(t) = r.state.clipboard_text() {
                        let t = t.replace("\r\n", "\n");
                        if !t.is_empty() {
                            r.state.egui_input_mut().events.push(egui::Event::Paste(t));
                        }
                    }
                }
                _ => {}
            }
        }
        if close && !cancel {
            self.exit(el);
        }
    }
}

impl Running {
    /// Pinta lo último dibujado, si ya hay con qué.
    fn paint_held(&mut self, ctx: &egui::Context) {
        let Some(p) = &mut self.painter else { return };
        let Some((prims, ppp)) = self.held.take() else { return };
        let deltas = std::mem::take(&mut self.held_textures);
        p.set_translucent(d3d::TRANSLUCENT.load(std::sync::atomic::Ordering::Relaxed));
        p.resize(self.window.inner_size().into());
        let clear = if p.translucent { [0.0; 4] } else { ctx.global_style().visuals.panel_fill.to_normalized_gamma_f32() };
        p.paint(clear, ppp, &prims, &deltas);
        self.painted = true;
    }

    /// La tarjeta está lista: deja WARP y sigue con ella. Cambiar detiene el bucle unos 50 ms
    /// (Windows suelta la cadena de intercambio de WARP antes de dar la nueva), así que se hace
    /// en un momento tranquilo: pasado el primer segundo y sin un botón del ratón pulsado. Se
    /// devuelve cuándo volver a mirar.
    fn switch_to_hardware(&mut self, ctx: &egui::Context) -> Option<Instant> {
        if !self.painter.as_ref().is_some_and(|p| p.warp) {
            return None;
        }
        let calm = self.shown_at? + Duration::from_secs(1);
        if Instant::now() < calm || self.state.is_any_pointer_button_down() {
            return Some(calm.max(Instant::now() + Duration::from_millis(100)));
        }
        let Some(Ok(dev)) = hardware(false) else { return None };
        let hwnd = hwnd_of(&self.window)?;
        let mut old = self.painter.take().unwrap();
        let textures = old.take_copies();
        // Una sola cadena de intercambio por ventana: la de WARP se suelta antes.
        drop(old);
        match d3d::Painter::new(HWND(hwnd as *mut _), self.window.inner_size().into(), dev, false) {
            Ok(mut p) => {
                p.adopt(textures);
                self.painter = Some(p);
                crate::trace::mark("pintando con la tarjeta");
            }
            // Sin la tarjeta se sigue con WARP (nuevo, con sus texturas).
            Err(_) => {
                if let Ok(d) = d3d::Device::warp()
                    && let Ok(mut p) = d3d::Painter::new(HWND(hwnd as *mut _), self.window.inner_size().into(), d, false)
                {
                    p.adopt(textures);
                    self.painter = Some(p);
                }
            }
        }
        ctx.request_repaint();
        None
    }
}

impl ApplicationHandler<UserEvent> for Runner {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.run.is_none()
            && self.make.is_some()
            && let Err(e) = self.start(el)
        {
            self.error = Some(e);
            el.exit();
        }
    }

    fn user_event(&mut self, _el: &ActiveEventLoop, ev: UserEvent) {
        use egui_winit::accesskit_winit::WindowEvent as A;
        match ev {
            UserEvent::Repaint(at) => self.schedule(at),
            UserEvent::Access(e) => {
                let Some(r) = &mut self.run else { return };
                match e.window_event {
                    A::InitialTreeRequested => {
                        self.ctx.enable_accesskit();
                        self.schedule(Instant::now());
                    }
                    A::ActionRequested(req) => {
                        r.state.on_accesskit_action_request(req);
                        self.schedule(Instant::now());
                    }
                    A::AccessibilityDeactivated => self.ctx.disable_accesskit(),
                }
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(r) = &mut self.run else { return };
        match &event {
            WindowEvent::RedrawRequested => {
                self.frame(el);
                return;
            }
            WindowEvent::CloseRequested => {
                r.info.events.push(egui::ViewportEvent::Close);
                self.schedule(Instant::now());
                return;
            }
            WindowEvent::Resized(s) => {
                if let Some(p) = &mut r.painter {
                    p.resize([s.width, s.height]);
                }
            }
            _ => {}
        }
        let resp = r.state.on_window_event(&r.window, &event);
        if resp.repaint {
            let now = Instant::now();
            self.schedule(now);
            // Al redimensionar Windows no devuelve el control al bucle: se pinta ahora.
            if matches!(event, WindowEvent::Resized(_)) {
                self.frame(el);
            }
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(r) = &mut self.run else { return };
        self.next_check = r.switch_to_hardware(&self.ctx);
        // Como mucho un fotograma por refresco de la pantalla (se presenta sin esperarlo).
        let earliest = self.last_paint.map(|t| t + self.frame_interval);
        let paced = |at: Instant| earliest.map_or(at, |e| at.max(e));
        if let Some(at) = self.next
            && paced(at) <= Instant::now()
        {
            self.frame(el);
        }
        let wake = match (self.next.map(paced), self.next_check) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        match wake {
            Some(at) => el.set_control_flow(ControlFlow::WaitUntil(at)),
            None => el.set_control_flow(ControlFlow::Wait),
        }
    }

}
