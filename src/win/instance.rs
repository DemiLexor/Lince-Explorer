//! Una sola ventana: si el explorador ya está abierto, abrir otra carpeta (desde el escritorio,
//! otra app o el menú contextual) se la pasa por una tubería con nombre y se abre en una pestaña.

use std::io::Write;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{CloseHandle, ERROR_PIPE_CONNECTED, GetLastError, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{PIPE_ACCESS_INBOUND, ReadFile};
use windows::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT};
use windows::core::PCWSTR;

use super::wide::wide;

fn pipe_name() -> String {
    // Una por usuario y sesión.
    let user = std::env::var("USERNAME").unwrap_or_default();
    let session = std::env::var("SESSIONNAME").unwrap_or_default();
    // Una copia de prueba (con su propia configuración) tiene su propia tubería.
    let test = std::env::var("EXPLORADOR_CONFIG").map(|d| format!("-{:x}", xxhash_rust::xxh3::xxh3_64(d.to_lowercase().as_bytes()))).unwrap_or_default();
    format!(r"\\.\pipe\lince-{user}-{session}{test}")
}

/// Pasa `path` (vacía = solo traer la ventana delante) al explorador que ya está abierto.
/// Devuelve false si no hay ninguno.
pub fn send_to_running(path: Option<&Path>) -> bool {
    let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(pipe_name()) else { return false };
    unsafe {
        // Que el otro proceso pueda ponerse delante (nosotros lo tenemos: nos acaba de abrir el usuario).
        let _ = windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(u32::MAX);
    }
    let s = path.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    f.write_all(s.as_bytes()).is_ok()
}

/// Escucha en un hilo lo que mandan otras instancias.
pub fn serve(on_open: impl Fn(Option<PathBuf>) + Send + 'static) {
    let name = wide(pipe_name());
    let _ = std::thread::Builder::new().name("una ventana".into()).spawn(move || {
        loop {
            let h = unsafe { CreateNamedPipeW(PCWSTR(name.as_ptr()), PIPE_ACCESS_INBOUND, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT, PIPE_UNLIMITED_INSTANCES, 0, 64 * 1024, 0, None) };
            if h == INVALID_HANDLE_VALUE {
                return;
            }
            let ok = unsafe { ConnectNamedPipe(h, None).is_ok() || GetLastError() == ERROR_PIPE_CONNECTED };
            if ok {
                let mut data = Vec::new();
                let mut buf = [0u8; 4096];
                loop {
                    let mut n = 0u32;
                    if unsafe { ReadFile(h, Some(&mut buf), Some(&mut n), None) }.is_err() || n == 0 {
                        break;
                    }
                    data.extend_from_slice(&buf[..n as usize]);
                    if data.len() > 64 * 1024 {
                        break;
                    }
                }
                let s = String::from_utf8_lossy(&data).trim().to_string();
                on_open((!s.is_empty()).then(|| PathBuf::from(s)));
            }
            unsafe {
                let _ = DisconnectNamedPipe(h);
                let _ = CloseHandle(h);
            }
        }
    });
}
