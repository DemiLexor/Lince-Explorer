//! Registro de Windows, solo en `HKEY_CURRENT_USER` (sin administrador y reversible): abrir
//! carpetas con este explorador, «Abrir en Explorador» en el menú contextual.

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, RegSetValueExW};
use windows::core::PCWSTR;

use super::wide::wide;

/// Escribe un valor de texto (`name` vacío = el valor predeterminado de la clave).
pub fn set(key: &str, name: &str, value: &str) -> Result<(), String> {
    unsafe {
        let mut h = HKEY::default();
        let k = wide(key);
        let r = RegCreateKeyExW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()), None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut h, None);
        if r != ERROR_SUCCESS {
            return Err(format!("No se pudo crear {key}: {r:?}"));
        }
        let v = wide(value);
        let bytes = std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 2);
        let n = wide(name);
        let r = RegSetValueExW(h, if name.is_empty() { PCWSTR::null() } else { PCWSTR(n.as_ptr()) }, None, REG_SZ, Some(bytes));
        let _ = RegCloseKey(h);
        if r != ERROR_SUCCESS {
            return Err(format!("No se pudo escribir {key}: {r:?}"));
        }
    }
    Ok(())
}

pub fn get(key: &str, name: &str) -> Option<String> {
    unsafe {
        let k = wide(key);
        let n = wide(name);
        let mut buf = vec![0u16; 1024];
        let mut len = (buf.len() * 2) as u32;
        let r = RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(k.as_ptr()),
            if name.is_empty() { PCWSTR::null() } else { PCWSTR(n.as_ptr()) },
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut len),
        );
        (r == ERROR_SUCCESS).then(|| super::wide::from_wide(&buf))
    }
}

/// Borra un valor (`name` vacío = el predeterminado).
pub fn delete_value(key: &str, name: &str) {
    unsafe {
        let k = wide(key);
        let n = wide(name);
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()), if name.is_empty() { PCWSTR::null() } else { PCWSTR(n.as_ptr()) });
    }
}

/// Borra la clave con todo lo que tenga dentro (no es error si no existe).
pub fn delete_tree(key: &str) {
    unsafe {
        let k = wide(key);
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()));
    }
}


fn exe() -> String {
    std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default()
}

/// «Abrir en Lince» en el menú contextual de carpetas, unidades y el fondo de una carpeta.
pub fn set_context_menu(on: bool, base: &str) -> Result<(), String> {
    for (class, arg) in [("Directory", "%1"), ("Drive", "%1"), (r"Directory\Background", "%V")] {
        let key = format!(r"{base}\{class}\shell\explorador");
        if on {
            set(&key, "", "Abrir en Lince")?;
            set(&key, "Icon", &exe())?;
            set(&format!(r"{key}\command"), "", &format!("\"{}\" \"{arg}\"", exe()))?;
        } else {
            delete_tree(&key);
        }
    }
    Ok(())
}

pub fn context_menu_on(base: &str) -> bool {
    get(&format!(r"{base}\Directory\shell\explorador\command"), "").is_some()
}

/// Abrir las carpetas con este explorador (doble clic en el escritorio, «Abrir carpeta» de otras
/// apps). Pone «explorador» como verbo predeterminado de carpetas y unidades; quitarlo devuelve
/// el del Explorador de Windows.
pub fn set_default(on: bool, base: &str) -> Result<(), String> {
    if on {
        set_context_menu(true, base)?;
    }
    for class in ["Directory", "Drive"] {
        let key = format!(r"{base}\{class}\shell");
        if on {
            set(&key, "", "explorador")?;
        } else if get(&key, "").as_deref() == Some("explorador") {
            // Solo se quita lo que pusimos nosotros.
            delete_value(&key, "");
        }
    }
    Ok(())
}

pub fn default_on(base: &str) -> bool {
    get(&format!(r"{base}\Directory\shell"), "").as_deref() == Some("explorador")
}

/// Win+E (y «Abrir en ventana nueva» de Este equipo) abren este explorador en «Este equipo». Es
/// la clave que usa Windows para ese atajo; quitarla devuelve el del Explorador de Windows.
const WIN_E: &str = r"CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}";

pub fn set_win_e(on: bool, base: &str) -> Result<(), String> {
    let key = format!(r"{base}\{WIN_E}");
    if on {
        let cmd = format!(r"{key}\shell\opennewwindow\command");
        set(&cmd, "", &format!("\"{}\" \"shell:MyComputerFolder\"", exe()))?;
        // Vacío: que Windows no use su propio controlador COM y ejecute la orden.
        set(&cmd, "DelegateExecute", "")?;
    } else if win_e_on(base) {
        delete_tree(&key);
    }
    Ok(())
}

pub fn win_e_on(base: &str) -> bool {
    get(&format!(r"{base}\{WIN_E}\shell\opennewwindow\command"), "").is_some_and(|c| {
        let c = c.to_lowercase();
        c.contains("lince") || c.contains("explorador")
    })
}

/// Donde viven las asociaciones del usuario.
pub const CLASSES: &str = r"Software\Classes";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_roundtrip_in_test_key() {
        // En una clave de pruebas, nunca en Software\Classes.
        let base = format!(r"Software\ExploradorPruebas{}", std::process::id());
        set_context_menu(true, &base).unwrap();
        assert!(context_menu_on(&base));
        assert!(get(&format!(r"{base}\Directory\Background\shell\explorador\command"), "").unwrap().ends_with("\"%V\""));
        set_default(true, &base).unwrap();
        assert!(default_on(&base));
        set_default(false, &base).unwrap();
        assert!(!default_on(&base));
        set_context_menu(false, &base).unwrap();
        assert!(!context_menu_on(&base));
        set_win_e(true, &base).unwrap();
        assert!(win_e_on(&base));
        set_win_e(false, &base).unwrap();
        assert!(!win_e_on(&base));
        delete_tree(&base);
        assert!(get(&base, "").is_none());
    }
}

/// Un número (DWORD) de `HKEY_CURRENT_USER`.
pub fn read_dword(key: &str, name: &str) -> Option<u32> {
    read_dword_in(HKEY_CURRENT_USER, key, name)
}

fn read_dword_in(root: HKEY, key: &str, name: &str) -> Option<u32> {
    use windows::Win32::System::Registry::RRF_RT_REG_DWORD;
    unsafe {
        let k = wide(key);
        let n = wide(name);
        let mut data: u32 = 0;
        let mut len = 4u32;
        let r = RegGetValueW(root, PCWSTR(k.as_ptr()), PCWSTR(n.as_ptr()), RRF_RT_REG_DWORD, None, Some(&mut data as *mut u32 as *mut _), Some(&mut len));
        (r == ERROR_SUCCESS).then_some(data)
    }
}

/// El número de compilación de Windows (22621 = Windows 11 22H2).
pub fn windows_build() -> Option<u32> {
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    unsafe {
        let k = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
        let n = wide("CurrentBuildNumber");
        let mut buf = vec![0u16; 64];
        let mut len = (buf.len() * 2) as u32;
        let r = RegGetValueW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr()), PCWSTR(n.as_ptr()), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut len));
        if r != ERROR_SUCCESS {
            return None;
        }
        super::wide::from_wide(&buf).trim().parse().ok()
    }
}
