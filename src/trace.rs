//! Marcas de tiempo del arranque (con `EXPLORADOR_TRAZA=archivo`): milisegundos desde que Windows
//! creó el proceso, para ver dónde se va el tiempo hasta el primer fotograma.

use std::io::Write;
use std::sync::OnceLock;

fn target() -> Option<&'static std::path::PathBuf> {
    static T: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    T.get_or_init(|| std::env::var_os("EXPLORADOR_TRAZA").map(Into::into)).as_ref()
}

/// Milisegundos desde que se creó el proceso.
pub fn since_start_ms() -> f64 {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let (mut c, mut e, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe {
        let _ = GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u);
    }
    let created = ((c.dwHighDateTime as u64) << 32) | c.dwLowDateTime as u64;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64 / 100) + 116_444_736_000_000_000;
    now.saturating_sub(created) as f64 / 10_000.0
}

/// ¿Se está trazando? (para no formatear textos que nadie va a leer)
pub fn on() -> bool {
    target().is_some()
}

pub fn mark(what: &str) {
    let Some(t) = target() else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(t) {
        let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| (d.as_micros() % 100_000_000) as f64 / 1000.0);
        let _ = writeln!(f, "{:8.1} ms  [{wall:.1}] {} {what}", since_start_ms(), std::process::id());
    }
}
