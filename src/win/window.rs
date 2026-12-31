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
    use windows::Win32::UI::WindowsAndMessaging::{IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow};
    let h = HWND(hwnd as *mut _);
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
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
