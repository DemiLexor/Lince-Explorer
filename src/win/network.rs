//! La red local: equipos que se ven (como «Red» del Explorador) y las carpetas compartidas de
//! cada uno (`\\equipo` se lista como una carpeta cuyas subcarpetas son sus recursos).

use std::path::{Component, Path, Prefix};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::NetManagement::NetApiBufferFree;
use windows::Win32::NetworkManagement::WNet::{
    NETRESOURCEW, RESOURCE_GLOBALNET, RESOURCETYPE_DISK, RESOURCEUSAGE_CONTAINER, WNetCloseEnum, WNetEnumResourceW, WNetOpenEnumW,
};
use windows::Win32::Storage::FileSystem::{NetShareEnum, SHARE_INFO_1};
use windows::core::PCWSTR;

/// `\\equipo` a secas (sin recurso compartido): `Some("equipo")`.
pub fn server_of(p: &Path) -> Option<String> {
    let s = p.to_str()?.trim_end_matches(['\\', '/']);
    let rest = s.strip_prefix(r"\\")?;
    (!rest.is_empty() && !rest.contains(['\\', '/']) && rest != "?" && rest != ".").then(|| rest.to_string())
}

/// El equipo de una ruta de red (`\\equipo` o `\\equipo\recurso\…`).
pub fn server_in(p: &Path) -> Option<String> {
    server_of(p).or_else(|| match p.components().next() {
        Some(Component::Prefix(x)) => match x.kind() {
            Prefix::UNC(s, _) | Prefix::VerbatimUNC(s, _) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        },
        _ => None,
    })
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn from_pwstr(p: windows::core::PWSTR) -> String {
    if p.is_null() { String::new() } else { unsafe { p.to_string().unwrap_or_default() } }
}

/// Carpetas compartidas de un equipo (sin las administrativas que acaban en `$`).
pub fn shares(server: &str) -> Result<Vec<(String, String)>, String> {
    let name = wide(&format!(r"\\{server}"));
    let mut buf: *mut u8 = std::ptr::null_mut();
    let (mut read, mut total) = (0u32, 0u32);
    let r = unsafe { NetShareEnum(PCWSTR(name.as_ptr()), 1, &mut buf, u32::MAX, &mut read, &mut total, None) };
    if r != 0 {
        if !buf.is_null() {
            unsafe { NetApiBufferFree(Some(buf as _)) };
        }
        return Err(match r {
            5 => "Acceso denegado: ese equipo pide usuario y contraseña (ábrelo una vez desde Windows)".into(),
            53 => "No se encuentra ese equipo en la red".into(),
            _ => std::io::Error::from_raw_os_error(r as i32).to_string(),
        });
    }
    let mut out = Vec::new();
    unsafe {
        let items = std::slice::from_raw_parts(buf as *const SHARE_INFO_1, read as usize);
        for it in items {
            // Solo discos (tipo 0); sin impresoras, IPC$ ni las especiales.
            if it.shi1_type.0 & 0xFF != 0 {
                continue;
            }
            let n = from_pwstr(it.shi1_netname);
            if n.is_empty() || n.ends_with('$') {
                continue;
            }
            out.push((n, from_pwstr(it.shi1_remark)));
        }
        NetApiBufferFree(Some(buf as _));
    }
    out.sort_by_key(|(n, _)| n.to_lowercase());
    Ok(out)
}

/// Los equipos que anuncia la red (el «Entorno de red» clásico). En redes modernas puede salir
/// vacío aunque haya equipos: entonces se llega escribiendo `\\nombre` o `\\IP`.
pub fn computers() -> Vec<String> {
    let mut out = Vec::new();
    unsafe { walk(None, &mut out, 0) };
    out.sort_by_key(|n| n.to_lowercase());
    out.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    out
}

unsafe fn walk(parent: Option<&NETRESOURCEW>, out: &mut Vec<String>, depth: usize) {
    if depth > 3 {
        return;
    }
    let mut h = HANDLE::default();
    let r = unsafe { WNetOpenEnumW(RESOURCE_GLOBALNET, RESOURCETYPE_DISK, RESOURCEUSAGE_CONTAINER, parent.map(|p| p as *const _), &mut h) };
    if r.0 != 0 {
        return;
    }
    let mut buf = vec![0u64; 16 * 1024 / 8];
    loop {
        let mut count = u32::MAX;
        let mut size = (buf.len() * 8) as u32;
        let r = unsafe { WNetEnumResourceW(h, &mut count, buf.as_mut_ptr() as _, &mut size) };
        if r.0 != 0 {
            break;
        }
        let items = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const NETRESOURCEW, count as usize) };
        for it in items {
            let remote = unsafe { from_pwstr(it.lpRemoteName) };
            // dwDisplayType 2 = servidor.
            if it.dwDisplayType == 2 {
                if let Some(s) = server_of(Path::new(&remote)) {
                    out.push(s);
                }
            } else if it.dwUsage & RESOURCEUSAGE_CONTAINER.0 != 0 {
                unsafe { walk(Some(it), out, depth + 1) };
            }
        }
    }
    unsafe {
        let _ = WNetCloseEnum(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_paths() {
        assert_eq!(server_of(Path::new(r"\\NAS")), Some("NAS".into()));
        assert_eq!(server_of(Path::new(r"\\192.168.0.5\")), Some("192.168.0.5".into()));
        assert_eq!(server_of(Path::new(r"\\NAS\fotos")), None);
        assert_eq!(server_of(Path::new(r"C:\x")), None);
        assert_eq!(server_of(Path::new(r"\\?\C:\x")), None);
        assert_eq!(server_in(Path::new(r"\\NAS\fotos\2024")).as_deref(), Some("NAS"));
        assert_eq!(server_in(Path::new(r"C:\Users")), None);
    }

    /// El propio equipo comparte al menos algo casi siempre; si no, al menos no falla mal.
    #[test]
    fn local_shares() {
        let host = std::env::var("COMPUTERNAME").unwrap();
        match shares(&host) {
            Ok(v) => assert!(v.iter().all(|(n, _)| !n.ends_with('$'))),
            Err(e) => panic!("{e}"),
        }
    }
}
