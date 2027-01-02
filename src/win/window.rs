//! La ventana sin marco de Windows (la barra de título la dibujamos nosotros, como en macOS):
//! esquinas redondeadas y sombra del sistema en Windows 11.

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::UI::Controls::MARGINS;

pub fn round_corners(hwnd: isize) {
    let hwnd = HWND(hwnd as *mut _);
    unsafe {
        let pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &pref as *const _ as *const _,
            std::mem::size_of_val(&pref) as u32,
        );
        // Un píxel de marco "extendido" basta para que DWM dibuje la sombra.
        let m = MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 1, cyBottomHeight: 0 };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &m);
    }
}

/// El material de Windows 11 detrás de la ventana: 0 ninguno, 2 Mica, 3 Acrylic, 4 Mica Alt.
/// Se ve donde la aplicación no pinta (con la cadena de intercambio translúcida). `dark` hace
/// que Windows lo tiña oscuro. En Windows 10 no hace nada (queda opaca).
pub fn set_backdrop(hwnd: isize, kind: u32, dark: bool) {
    use windows::Win32::Graphics::Dwm::{DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE};
    let hwnd = HWND(hwnd as *mut _);
    unsafe {
        let d: i32 = dark.into();
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &d as *const _ as *const _, 4);
        // Primero ninguno y luego el pedido: así DWM vuelve a teñirlo con el tema de ahora.
        let none: i32 = 1;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &none as *const _ as *const _, 4);
        let k: i32 = if kind == 0 { 1 } else { kind as i32 };
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &k as *const _ as *const _, 4);
        // Todo el cliente como «marco»: DWM pone el material debajo de lo que no es opaco. Sin la
        // franja de arriba (con ella, DWM dibujaría sus botones de la ventana sobre los nuestros):
        // las de los lados y la de abajo, tan anchas, ya lo cubren todo.
        let m = if kind == 0 {
            MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 1, cyBottomHeight: 0 }
        } else {
            MARGINS { cxLeftWidth: 10000, cxRightWidth: 10000, cyTopHeight: 0, cyBottomHeight: 10000 }
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &m);
        // Que DWM vuelva a mirar el marco (si no, a veces sigue con el tema de antes).
        use windows::Win32::UI::WindowsAndMessaging::{SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos};
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// Windows 11 22H2 o más nuevo (el material de fondo de DWM).
pub fn has_backdrop() -> bool {
    crate::win::registry::windows_build().is_some_and(|b| b >= 22621)
}

/// El color de acento de Windows (Configuración › Personalización › Colores).
pub fn system_accent() -> Option<[u8; 3]> {
    let v = crate::win::registry::read_dword(r"Software\Microsoft\Windows\DWM", "AccentColor")?;
    // ABGR
    Some([(v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8])
}

/// Atajo global Ctrl+Alt+Espacio: trae la ventana al frente desde cualquier aplicación y llama
/// a `on_press` (que abre la paleta). En su propio hilo, que recibe el WM_HOTKEY.
/// (Alt+Espacio a secas es el menú de ventana de Windows y suele usarlo PowerToys Run.)
pub fn global_hotkey(hwnd: isize, on_press: impl Fn() + Send + 'static) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, VK_SPACE};
    use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, IsIconic, MSG, SW_RESTORE, SetForegroundWindow, ShowWindow, WM_HOTKEY};
    let _ = std::thread::Builder::new().name("atajo global".into()).spawn(move || unsafe {
        if RegisterHotKey(None, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32).is_err() {
            return; // Otra aplicación ya lo tiene.
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_HOTKEY {
                if HOTKEY_MINI.load(std::sync::atomic::Ordering::Relaxed) {
                    on_press();
                    continue;
                }
                let h = HWND(hwnd as *mut _);
                if !windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(h).as_bool() {
                    let _ = ShowWindow(h, windows::Win32::UI::WindowsAndMessaging::SW_SHOW);
                }
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
                on_press();
            }
        }
    });
}

/// Restaura la ventana si está minimizada y la pone delante.
pub fn bring_to_front(hwnd: isize) {
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::WindowsAndMessaging::{BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow};
    let h = HWND(hwnd as *mut _);
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        if SetForegroundWindow(h).as_bool() {
            return;
        }
        // Windows no deja ponerse delante a quien no recibió la última tecla (pasa con Win+E,
        // que llega por el gancho del teclado): se comparte la cola de entrada de la ventana de
        // delante un momento y entonces sí.
        let fg = GetForegroundWindow();
        let theirs = GetWindowThreadProcessId(fg, None);
        let ours = GetCurrentThreadId();
        if theirs != 0 && theirs != ours && AttachThreadInput(ours, theirs, true).as_bool() {
            let _ = BringWindowToTop(h);
            let _ = SetForegroundWindow(h);
            let _ = AttachThreadInput(ours, theirs, false);
        }
    }
}

/// Win+E es de Explorer: lo registra él y nadie más puede (`RegisterHotKey` falla), y en las
/// versiones nuevas de Windows 11 ya no pasa por la clave del registro que lo redirigía. Así que,
/// con la opción puesta y el explorador abierto (o en segundo plano), un gancho de teclado se
/// queda con Win+E antes que Explorer y llama a `on_press`. Sin el explorador abierto queda la
/// clave del registro, que sirve en las versiones que aún la miran.
static WIN_E_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static WIN_E_PRESS: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();
static WIN_E_THREAD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Se soltó la E: cada pulsación abre una sola vez (la tecla repite mientras se mantiene).
static WIN_E_HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const WM_WIN_E: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 7;

/// Lo que hace Win+E (al arrancar, una vez).
pub fn win_e_action(on_press: impl Fn() + Send + Sync + 'static) {
    let _ = WIN_E_PRESS.set(Box::new(on_press));
}

/// Enciende o apaga el gancho de Win+E. El hilo se crea la primera vez que se enciende; apagado
/// solo deja pasar las teclas (y sin encenderlo nunca, no hay gancho).
pub fn win_e_hook(on: bool) {
    use std::sync::atomic::Ordering;
    static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    WIN_E_ON.store(on, Ordering::Relaxed);
    if !on || STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    let _ = std::thread::Builder::new().name("win+e".into()).spawn(|| unsafe {
        use windows::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows::Win32::System::Threading::GetCurrentThreadId;
        use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, SetWindowsHookExW, TranslateMessage, WH_KEYBOARD_LL};
        WIN_E_THREAD.store(GetCurrentThreadId(), Ordering::Relaxed);
        let module = GetModuleHandleW(None).ok().map(|m| m.into());
        let Ok(_hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(win_e_proc), module, 0) else { return };
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_WIN_E {
                // Fuera del gancho (que debe volver enseguida): una tecla que no hace nada para
                // que al soltar Win no se abra el menú Inicio, y luego abrir.
                mask_start_menu();
                if let Some(f) = WIN_E_PRESS.get() {
                    f();
                }
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

unsafe extern "system" fn win_e_proc(code: i32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
    use std::sync::atomic::Ordering;
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT};
    use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_INJECTED, PostThreadMessageW, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP};
    unsafe {
        if code == HC_ACTION as i32 && WIN_E_ON.load(Ordering::Relaxed) {
            let k = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
            let msg = wparam.0 as u32;
            if k.vkCode == 'E' as u32 && (k.flags & LLKHF_INJECTED).0 == 0 {
                let down = |vk: u16| GetAsyncKeyState(vk as i32) as u16 & 0x8000 != 0;
                let win = down(VK_LWIN.0) || down(VK_RWIN.0);
                let others = down(VK_CONTROL.0) || down(VK_MENU.0) || down(VK_SHIFT.0);
                if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                    if win && !others {
                        if !WIN_E_HELD.swap(true, Ordering::Relaxed) {
                            let _ = PostThreadMessageW(WIN_E_THREAD.load(Ordering::Relaxed), WM_WIN_E, WPARAM(0), LPARAM(0));
                        }
                        return LRESULT(1);
                    }
                } else if (msg == WM_KEYUP || msg == WM_SYSKEYUP) && WIN_E_HELD.swap(false, Ordering::Relaxed) {
                    return LRESULT(1);
                }
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }
}

/// Pulsa y suelta una tecla sin asignar (0xE8): Windows ve que Win se usó en una combinación y
/// no abre el menú Inicio al soltarla.
fn mask_start_menu() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY};
    let key = |flags| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: flags, ..Default::default() } } };
    let inputs = [key(Default::default()), key(KEYEVENTF_KEYUP)];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Esconde la ventana (sigue viva en segundo plano, sin botón en la barra de tareas).
pub fn hide(hwnd: isize) {
    use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
    unsafe {
        let _ = ShowWindow(HWND(hwnd as *mut _), SW_HIDE);
    }
}

/// Vuelve a mostrar la ventana escondida (o minimizada) y la pone delante. Se puede llamar desde
/// cualquier hilo: con la ventana escondida, el bucle de egui no pinta hasta que se ve.
pub fn show(hwnd: isize) {
    use windows::Win32::UI::WindowsAndMessaging::{IsWindowVisible, SW_SHOW, ShowWindow};
    let h = HWND(hwnd as *mut _);
    unsafe {
        if !IsWindowVisible(h).as_bool() {
            let _ = ShowWindow(h, SW_SHOW);
        }
    }
    bring_to_front(hwnd);
}

pub fn is_visible(hwnd: isize) -> bool {
    unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(HWND(hwnd as *mut _)).as_bool() }
}

/// Devuelve al sistema las páginas de memoria que no se están usando (lo que el Administrador de
/// tareas cuenta como «Memoria»). Lo que haga falta después vuelve solo, desde la RAM en espera.
pub fn trim_memory() {
    use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

/// El atajo global abre Lince Mini (el hilo del atajo no toca la ventana: lo hace la aplicación).
pub static HOTKEY_MINI: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Dónde y cómo estaba la ventana antes de pasar a Lince Mini.
#[derive(Clone)]
pub struct Placement {
    wp: windows::Win32::UI::WindowsAndMessaging::WINDOWPLACEMENT,
    pub visible: bool,
}

pub fn placement(hwnd: isize) -> Placement {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, WINDOWPLACEMENT};
    let mut wp = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    unsafe {
        let _ = GetWindowPlacement(HWND(hwnd as *mut _), &mut wp);
    }
    Placement { wp, visible: is_visible(hwnd) }
}

/// Lince Mini: `w`×`h` puntos junto al ratón (dentro de la pantalla donde está), siempre encima.
/// No la enseña si estaba escondida (eso lo hace el primer fotograma).
pub fn enter_mini(hwnd: isize, w: f32, h: f32, topmost: bool) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, HWND_TOPMOST, IsZoomed, SW_RESTORE, SWP_NOACTIVATE, SetWindowPos, ShowWindow};
    let hw = HWND(hwnd as *mut _);
    unsafe {
        if IsZoomed(hw).as_bool() && is_visible(hwnd) {
            let _ = ShowWindow(hw, SW_RESTORE);
        }
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut mi);
        let wa = mi.rcWork;
        // El tamaño en píxeles con la escala de esa pantalla (la ventana se mueve a ella).
        let dpi = windows::Win32::UI::HiDpi::GetDpiForMonitor;
        let mut dx = 0u32;
        let mut dy = 0u32;
        let scale = if dpi(mon, windows::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI, &mut dx, &mut dy).is_ok() && dx > 0 { dx as f32 / 96.0 } else { GetDpiForWindow(hw) as f32 / 96.0 };
        let (pw, ph) = ((w * scale) as i32, (h * scale) as i32);
        let x = (pt.x - pw / 2).clamp(wa.left + 8, (wa.right - pw - 8).max(wa.left));
        let y = (pt.y - 40).clamp(wa.top + 8, (wa.bottom - ph - 8).max(wa.top));
        let _ = SetWindowPos(hw, topmost.then_some(HWND_TOPMOST), x, y, pw, ph, SWP_NOACTIVATE | if topmost { Default::default() } else { windows::Win32::UI::WindowsAndMessaging::SWP_NOZORDER });
    }
}

/// Deja la ventana como estaba antes de Lince Mini (sin «siempre encima»). Si estaba escondida,
/// se esconde. Sin `activate` (se cerró al usar otro programa) se queda detrás de ese programa.
pub fn leave_mini(hwnd: isize, p: &Placement, activate: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, HWND_NOTOPMOST, SW_HIDE, SW_SHOWMAXIMIZED, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPlacement, SetWindowPos};
    let hw = HWND(hwnd as *mut _);
    unsafe {
        if !p.visible {
            hide(hwnd);
        }
        let _ = SetWindowPos(hw, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        let mut wp = p.wp;
        if !p.visible {
            wp.showCmd = SW_HIDE.0 as u32;
        } else if !activate && wp.showCmd != SW_SHOWMAXIMIZED.0 as u32 {
            wp.showCmd = SW_SHOWNOACTIVATE.0 as u32;
        }
        let _ = SetWindowPlacement(hw, &wp);
        let fg = GetForegroundWindow();
        if p.visible && !activate && !fg.is_invalid() && fg != hw {
            let _ = SetWindowPos(hw, Some(fg), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
}
