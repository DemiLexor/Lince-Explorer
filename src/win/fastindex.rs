//! Índice rápido (opcional, en Configuración › Búsqueda): como hace Everything, los índices de
//! las unidades NTFS se rehacen leyendo la MFT (segundos) y no recorriendo carpetas (minutos), y
//! se mantienen al día leyendo el diario USN en vez de vigilar la unidad entera.
//!
//! Leer la MFT pide ser administrador. Para no preguntar cada vez, al activarlo (con un solo
//! permiso de Windows) se deja una copia de Lince en Archivos de programa, donde solo un
//! administrador puede cambiarla, y una tarea programada que la ejecuta con permisos elevados
//! cuando Lince la pide. La copia solo sabe hacer una cosa: leer la MFT de las unidades pedidas y
//! dejar los índices en la carpeta de índices del usuario. Desactivarlo quita las dos cosas.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const NO_WINDOW: u32 = 0x0800_0000;
const TASK: &str = r"\Lince Explorer\Indice MFT";
/// Lo que escribe el ayudante al terminar, como última línea de `mft.log`.
const DONE: &str = "-- fin --";

/// Dónde vive la copia: una carpeta de Archivos de programa que solo un administrador puede cambiar.
pub fn helper_dir() -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramW6432").or_else(|| std::env::var_os("ProgramFiles"))?;
    Some(PathBuf::from(pf).join("Lince Explorer Indexador"))
}

fn helper_exe() -> Option<PathBuf> {
    Some(helper_dir()?.join("lince.exe"))
}

/// ¿Está puesto el ayudante?
pub fn installed() -> bool {
    helper_exe().is_some_and(|e| e.is_file())
}

/// La versión de Lince de la que se copió el ayudante.
pub fn installed_version() -> Option<String> {
    let v = std::fs::read_to_string(helper_dir()?.join("version.txt")).ok()?;
    Some(v.trim().to_string())
}

fn schtasks(args: &[&str]) -> Result<(), String> {
    let out = Command::new("schtasks.exe").args(args).creation_flags(NO_WINDOW).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if msg.is_empty() { format!("schtasks terminó con {}", out.status.code().unwrap_or(-1)) } else { msg })
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Con permisos de administrador (`lince --activar-indice-rapido <carpeta>`): copia Lince a
/// Archivos de programa y registra la tarea que lo ejecuta sobre `index_dir`.
pub fn install(index_dir: &Path) -> Result<(), String> {
    let hd = helper_dir().ok_or("no se encontró Archivos de programa")?;
    std::fs::create_dir_all(&hd).map_err(|e| e.to_string())?;
    let exe = hd.join("lince.exe");
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    std::fs::copy(&me, &exe).map_err(|e| format!("no se pudo copiar el ayudante: {e}"))?;
    let _ = std::fs::write(hd.join("version.txt"), env!("CARGO_PKG_VERSION"));
    let user = match (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) {
        (Ok(d), Ok(u)) if !d.is_empty() => format!("{d}\\{u}"),
        (_, Ok(u)) => u,
        _ => return Err("no se sabe qué usuario es".into()),
    };
    let xml = task_xml(&user, &exe, index_dir);
    // El XML se deja en la carpeta protegida (no en TEMP, que el usuario puede cambiar entretanto).
    let file = hd.join("tarea.xml");
    write_utf16(&file, &xml)?;
    let r = schtasks(&["/Create", "/TN", TASK, "/XML", &file.to_string_lossy(), "/F"]);
    let _ = std::fs::remove_file(&file);
    r
}

fn write_utf16(file: &Path, text: &str) -> Result<(), String> {
    let mut bytes = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    std::fs::write(file, bytes).map_err(|e| e.to_string())
}

/// La tarea: sin disparadores (solo se ejecuta cuando Lince la pide), elevada, como `user`.
fn task_xml(user: &str, exe: &Path, index_dir: &Path) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>Lince Explorer</Author>
    <Description>Lince Explorer: rehace el índice de búsqueda leyendo la MFT de NTFS cuando Lince lo pide.</Description>
  </RegistrationInfo>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <ExecutionTimeLimit>PT30M</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{cmd}</Command>
      <Arguments>--indice-mft-tarea "{dir}"</Arguments>
    </Exec>
  </Actions>
</Task>
"#,
        user = xml_escape(user),
        cmd = xml_escape(&exe.to_string_lossy()),
        dir = xml_escape(&index_dir.to_string_lossy()),
    )
}

/// Con permisos de administrador (`lince --desactivar-indice-rapido`): quita la tarea y la copia.
pub fn uninstall() -> Result<(), String> {
    let _ = schtasks(&["/Delete", "/TN", TASK, "/F"]);
    let _ = schtasks(&["/Delete", "/TN", r"\Lince Explorer", "/F"]);
    if let Some(hd) = helper_dir()
        && hd.exists()
    {
        std::fs::remove_dir_all(&hd).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Lo que hace la copia elevada (`--indice-mft-tarea <carpeta>`): crea en su propia carpeta
/// protegida los índices de las unidades pedidas en `mft.want` (o de todas las NTFS fijas) y los
/// copia a la carpeta de índices del usuario. Devuelve el código de salida.
pub fn task_main(index_dir: &Path) -> i32 {
    // Se trabaja con permisos elevados sobre una carpeta que el usuario puede cambiar: si no es
    // una carpeta de verdad (un enlace o una unión que lleva a otro sitio), no se toca nada.
    if !real_dir(index_dir) {
        return 2;
    }
    let Some(hd) = helper_dir() else { return 3 };
    let stage = hd.join("trabajo");
    let _ = std::fs::remove_dir_all(&stage);
    if std::fs::create_dir_all(&stage).is_err() {
        return 3;
    }
    // Solo se aceptan raíces de unidad («C:\»): lo demás del archivo se ignora.
    let want: Option<Vec<PathBuf>> = std::fs::read_to_string(index_dir.join("mft.want")).ok().map(|s| {
        s.lines()
            .map(str::trim)
            .filter(|l| {
                let b = l.as_bytes();
                b.len() == 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\'
            })
            .map(PathBuf::from)
            .collect()
    });
    let mut log = crate::search::service::build_from_mft_for(&stage, want.as_deref());
    let mut files: Vec<PathBuf> = std::fs::read_dir(&stage).map(|rd| rd.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    // Primero los índices y después sus marcas: sin marca, Lince no aplica cambios a un índice a medias.
    files.sort_by_key(|p| p.extension().is_some_and(|e| e == "usn"));
    for f in &files {
        if let Some(name) = f.file_name() {
            let dest = index_dir.join(name);
            if name.to_string_lossy().ends_with(".idx") {
                let _ = std::fs::remove_file(dest.with_extension("usn"));
            }
            // Se quita antes lo que hubiera con ese nombre: así no se escribe a través de un enlace.
            let _ = std::fs::remove_file(&dest);
            if let Err(e) = std::fs::copy(f, &dest) {
                log.push_str(&format!("no se pudo dejar {}: {e}\n", name.to_string_lossy()));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&stage);
    log.push_str(DONE);
    log.push('\n');
    let out = index_dir.join("mft.log");
    let _ = std::fs::remove_file(&out);
    let _ = std::fs::OpenOptions::new().write(true).create_new(true).open(&out).and_then(|mut f| std::io::Write::write_all(&mut f, log.as_bytes()));
    if log.contains(" entradas en ") { 0 } else { 1 }
}

/// ¿Es `dir` una carpeta de verdad, sin enlaces ni uniones en el camino? (Se mira cada carpeta:
/// comparar con la ruta resuelta fallaría con los nombres cortos, como «RUNNER~1».)
fn real_dir(dir: &Path) -> bool {
    if !dir.is_absolute() || !dir.is_dir() {
        return false;
    }
    dir.ancestors()
        .filter(|a| a.parent().is_some())
        .all(|a| std::fs::symlink_metadata(a).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()))
}

/// Pide a la tarea los índices de `roots` desde la MFT, sin preguntar nada, y espera a que acabe.
/// Devuelve el resumen del ayudante.
pub fn run(index_dir: &Path, roots: &[PathBuf], cancel: &AtomicBool) -> Result<String, String> {
    if !installed() {
        return Err("el índice rápido no está activado".into());
    }
    let log = index_dir.join("mft.log");
    let _ = std::fs::remove_file(&log);
    let want: String = roots.iter().map(|r| format!("{}\n", r.display())).collect();
    std::fs::write(index_dir.join("mft.want"), want).map_err(|e| e.to_string())?;
    schtasks(&["/Run", "/TN", TASK])?;
    let stage = helper_dir().map(|d| d.join("trabajo"));
    let t = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelado".into());
        }
        std::thread::sleep(Duration::from_millis(250));
        if let Ok(s) = std::fs::read_to_string(&log)
            && s.trim_end().ends_with(DONE)
        {
            let s = s.trim_end().trim_end_matches(DONE).trim().to_string();
            return if s.contains(" entradas en ") { Ok(s) } else { Err(if s.is_empty() { "sin resultado".into() } else { s.replace('\n', " · ") }) };
        }
        // Si el ayudante no arrancó (o se negó) en 20 s, no se le espera más; trabajando, hasta 30 min.
        let working = stage.as_ref().is_some_and(|s| s.exists());
        if (!working && t.elapsed() > Duration::from_secs(20)) || t.elapsed() > Duration::from_secs(30 * 60) {
            return Err("el ayudante no respondió".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_folders() {
        let dir = std::env::temp_dir().join(format!("lince-real-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(real_dir(&dir));
        assert!(!real_dir(&dir.join("no-existe")));
        // Una unión que lleva a otra carpeta no vale.
        let link = std::env::temp_dir().join(format!("lince-union-{}", std::process::id()));
        let made = Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&link).arg(&dir).creation_flags(NO_WINDOW).status().is_ok_and(|s| s.success());
        if made {
            assert!(!real_dir(&link));
            let _ = std::fs::remove_dir(&link);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Que Windows acepte la tarea (registrada sin elevar y quitada enseguida).
    /// `cargo test -- --ignored task_xml_accepted`
    #[test]
    #[ignore]
    fn task_xml_accepted() {
        let user = format!("{}\\{}", std::env::var("USERDOMAIN").unwrap(), std::env::var("USERNAME").unwrap());
        let dir = std::env::temp_dir().join(format!("lince-tarea-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Sin elevar no se puede registrar con «HighestAvailable»: se prueba lo demás.
        let xml = task_xml(&user, Path::new(r"C:\No existe & <raro>\lince.exe"), &dir).replace("HighestAvailable", "LeastPrivilege");
        let file = dir.join("t.xml");
        write_utf16(&file, &xml).unwrap();
        let name = r"\LincePruebaTarea";
        let r = schtasks(&["/Create", "/TN", name, "/XML", &file.to_string_lossy(), "/F"]);
        let _ = schtasks(&["/Delete", "/TN", name, "/F"]);
        let _ = std::fs::remove_dir_all(&dir);
        r.unwrap();
    }
}
