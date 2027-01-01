//! Acciones que se delegan en el shell de Windows: abrir, "Abrir con", Propiedades,
//! Papelera de reciclaje, terminal y mostrar en el Explorador.

use std::path::{Path, PathBuf};

use windows::Win32::{
    Foundation::HWND,
    System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL},
    UI::{
        Shell::{
            FO_COPY, FO_DELETE, FO_MOVE, FOF_ALLOWUNDO, FOF_RENAMEONCOLLISION, FILEOPERATION_FLAGS, FOF_NOCONFIRMATION, FOF_WANTNUKEWARNING, OAIF_ALLOW_REGISTRATION,
            OAIF_EXEC, OPENASINFO, SHFILEOPSTRUCTW, SHFileOperationW, SHOP_FILEPATH,
            SHObjectProperties, SHOpenWithDialog, ShellExecuteW,
        },
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};
use windows::core::PCWSTR;

use super::wide::wide;

/// Abre un archivo con su programa predeterminado (o una carpeta / URL / programa).
pub fn open(path: &Path) -> Result<(), String> {
    let dir = path.parent().map(wide);
    shell_execute("open", &path.as_os_str().to_string_lossy(), None, dir.as_deref())
}

/// Ejecuta un comando escrito en la barra de direcciones ("cmd", "code .", "wt"…) en `dir`.
pub fn run_command(cmdline: &str, dir: &Path) -> Result<(), String> {
    let cmdline = cmdline.trim();
    let (prog, args) = match cmdline.split_once(' ') {
        Some((p, a)) => (p, Some(a.trim())),
        None => (cmdline, None),
    };
    let d = wide(dir);
    shell_execute("open", prog, args, Some(&d))
}

fn shell_execute(verb: &str, file: &str, params: Option<&str>, dir: Option<&[u16]>) -> Result<(), String> {
    let verb = wide(verb);
    let file_w = wide(file);
    let params = params.map(wide);
    let r = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file_w.as_ptr()),
            params.as_ref().map_or(PCWSTR::null(), |p| PCWSTR(p.as_ptr())),
            dir.map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
            SW_SHOWNORMAL,
        )
    };
    if r.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!("No se pudo abrir \"{file}\" (código {})", r.0 as isize))
    }
}

/// El diálogo "Abrir con" de Windows.
pub fn open_with(path: &Path) -> Result<(), String> {
    let p = wide(path);
    let info = OPENASINFO {
        pcszFile: PCWSTR(p.as_ptr()),
        pcszClass: PCWSTR::null(),
        oaifInFlags: OAIF_ALLOW_REGISTRATION | OAIF_EXEC,
    };
    unsafe { SHOpenWithDialog(None, &info) }.map_err(|e| e.message())
}

/// La hoja de Propiedades de Windows (debe llamarse desde el hilo de la ventana).
pub fn properties(path: &Path) {
    let p = wide(path);
    unsafe {
        let _ = SHObjectProperties(None::<HWND>, SHOP_FILEPATH, PCWSTR(p.as_ptr()), PCWSTR::null());
    }
}

/// Envía a la Papelera de reciclaje (con el motor de Windows: se puede restaurar desde la Papelera).
/// Bloqueante: llamar desde un hilo de trabajo.
pub fn recycle(paths: &[PathBuf]) -> Result<(), String> {
    recycle_tracked(paths).map(|_| ())
}

/// A la Papelera con la nuestra (instantánea) y lo que no se pueda, con el motor de Windows.
/// Devuelve lo que mandó la nuestra, para poder deshacerlo.
pub fn recycle_tracked(paths: &[PathBuf]) -> Result<Vec<super::trash::Trashed>, String> {
    let (done, rest) = super::trash::recycle(paths);
    recycle_shell(&rest)?;
    Ok(done)
}

fn recycle_shell(paths: &[PathBuf]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    // Lista de rutas separadas por NUL y terminada en doble NUL.
    let mut from: Vec<u16> = Vec::new();
    for p in paths {
        from.extend(wide(p));
    }
    from.push(0);
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING).0 as u16,
        ..Default::default()
    };
    let r = unsafe { SHFileOperationW(&mut op) };
    if r == 0 {
        Ok(())
    } else {
        Err(format!("No se pudo enviar a la Papelera (código {r:#x})"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileOp {
    Copy,
    Move,
    /// Borrar sin pasar por la Papelera.
    Delete,
}

/// Copia, mueve o borra con el motor del shell: muestra el progreso y los conflictos como el
/// Explorador y se puede deshacer. Bloqueante: llamar desde un hilo de trabajo.
/// Devuelve, para copiar y mover, dónde acabó cada elemento (origen, destino).
pub fn file_op(op: FileOp, from: &[PathBuf], to: Option<&Path>) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let dests: Vec<PathBuf> = match to {
        Some(t) => from.iter().filter_map(|f| f.file_name().map(|n| t.join(n))).collect(),
        None => Vec::new(),
    };
    // Pegar en la misma carpeta crea "nombre - copia", como el Explorador.
    let same_folder = op == FileOp::Copy && to.is_some_and(|t| from.iter().any(|f| f.parent() == Some(t)));
    run_op(op, from, to.map(|t| vec![t.to_path_buf()]).unwrap_or_default(), same_folder, false).map(|renamed| {
        from.iter()
            .cloned()
            .zip(dests)
            .map(|(f, d)| {
                // Si Windows tuvo que cambiar el nombre (conflicto), el destino real es otro.
                let real = renamed.iter().find(|(o, _)| o == &f || o.file_name() == d.file_name() && o.parent() == d.parent()).map(|(_, n)| n.clone());
                (f, real.unwrap_or(d))
            })
            .collect()
    })
}

/// Mueve o copia cada elemento a su propio destino (ruta completa): para deshacer y rehacer.
pub fn file_op_pairs(op: FileOp, pairs: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    let from: Vec<PathBuf> = pairs.iter().map(|(f, _)| f.clone()).collect();
    let to: Vec<PathBuf> = pairs.iter().map(|(_, t)| t.clone()).collect();
    run_op(op, &from, to, false, true).map(|_| ())
}

fn run_op(op: FileOp, from: &[PathBuf], to: Vec<PathBuf>, rename_on_collision: bool, multi: bool) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    use windows::Win32::UI::Shell::{FOF_MULTIDESTFILES, FOF_WANTMAPPINGHANDLE, SHFreeNameMappings, SHNAMEMAPPINGW};
    if from.is_empty() {
        return Ok(Vec::new());
    }
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
    }
    let list = |v: &[PathBuf]| {
        let mut out: Vec<u16> = Vec::new();
        for p in v {
            out.extend(wide(p));
        }
        out.push(0);
        out
    };
    let src = list(from);
    let dst = list(&to);
    let mut flags: FILEOPERATION_FLAGS = FOF_ALLOWUNDO | FOF_WANTMAPPINGHANDLE;
    if rename_on_collision {
        flags |= FOF_RENAMEONCOLLISION;
    }
    if multi {
        flags |= FOF_MULTIDESTFILES;
    }
    if op == FileOp::Delete {
        flags = FOF_NOCONFIRMATION;
    }
    let mut s = SHFILEOPSTRUCTW {
        wFunc: match op {
            FileOp::Copy => FO_COPY,
            FileOp::Move => FO_MOVE,
            FileOp::Delete => FO_DELETE,
        },
        pFrom: PCWSTR(src.as_ptr()),
        pTo: if to.is_empty() { PCWSTR::null() } else { PCWSTR(dst.as_ptr()) },
        fFlags: flags.0 as u16,
        ..Default::default()
    };
    let r = unsafe { SHFileOperationW(&mut s) };
    // Los nombres que Windows cambió por conflicto ("nombre - copia", "nombre (2)").
    let mut renamed = Vec::new();
    if !s.hNameMappings.is_null() {
        #[repr(C)]
        struct HandleToMappings {
            count: u32,
            mappings: *const SHNAMEMAPPINGW,
        }
        unsafe {
            let h = &*(s.hNameMappings as *const HandleToMappings);
            for k in 0..h.count as usize {
                let m = &*h.mappings.add(k);
                let read = |p: windows::core::PWSTR, n: i32| String::from_utf16_lossy(std::slice::from_raw_parts(p.0, n.max(0) as usize));
                renamed.push((PathBuf::from(read(m.pszOldPath, m.cchOldPath)), PathBuf::from(read(m.pszNewPath, m.cchNewPath))));
            }
            SHFreeNameMappings(Some(windows::Win32::Foundation::HANDLE(s.hNameMappings)));
        }
    }
    if r == 0 || s.fAnyOperationsAborted.as_bool() {
        Ok(renamed)
    } else {
        Err(format!("La operación no se completó (código {r:#x})"))
    }
}

/// Abre Windows Terminal (o, si no está, PowerShell) en `dir`.
pub fn open_terminal(dir: &Path) {
    let ok = std::process::Command::new("wt.exe").arg("-d").arg(dir).spawn().is_ok();
    if !ok {
        let _ = std::process::Command::new("powershell.exe").current_dir(dir).spawn();
    }
}

/// Muestra el elemento seleccionado en el Explorador de Windows.
pub fn reveal_in_explorer(path: &Path) {
    let _ = std::process::Command::new("explorer.exe")
        .arg(format!("/select,{}", path.display()))
        .spawn();
}

/// Prioridad de CPU "por debajo de lo normal" sin tocar la de disco: para construir el índice,
/// que tiene que leer rápido pero ceder la CPU a lo que el usuario está haciendo.
pub fn below_normal_thread() {
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

/// ¿Windows está en modo oscuro para las aplicaciones?
pub fn system_dark() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let val = wide("AppsUseLightTheme");
    let mut data: u32 = 1;
    let mut len = std::mem::size_of::<u32>() as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(val.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut _),
            Some(&mut len),
        )
    };
    r.is_ok() && data == 0
}

/// Ejecuta este mismo programa con permisos de administrador (Windows pregunta con UAC) y espera
/// a que acabe. Devuelve su código de salida; si el usuario dice que no, un error claro.
pub fn run_self_elevated(args: &str) -> Result<u32, String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let file = wide(&exe);
    let verb = wide(Path::new("runas"));
    let params: Vec<u16> = args.encode_utf16().chain(std::iter::once(0)).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: 0,
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut info).map_err(|e| if e.code().0 as u32 == 0x8007_04C7 { "Cancelado: no se dio permiso".to_string() } else { e.to_string() })?;
        if info.hProcess.is_invalid() {
            return Err("No se pudo seguir al ayudante".into());
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 0u32;
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        Ok(code)
    }
}

/// El cuadro «Abrir» de Windows para elegir una imagen. Bloquea hasta que se cierra.
pub fn pick_image(owner: Option<isize>, title: &str) -> Option<PathBuf> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let (n1, s1) = (wide("Imágenes"), wide("*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif;*.ico;*.svg;*.tif;*.tiff"));
        let (n2, s2) = (wide("Todos los archivos"), wide("*.*"));
        let specs = [COMDLG_FILTERSPEC { pszName: PCWSTR(n1.as_ptr()), pszSpec: PCWSTR(s1.as_ptr()) }, COMDLG_FILTERSPEC { pszName: PCWSTR(n2.as_ptr()), pszSpec: PCWSTR(s2.as_ptr()) }];
        let _ = d.SetFileTypes(&specs);
        let t = wide(title);
        let _ = d.SetTitle(PCWSTR(t.as_ptr()));
        let _ = d.SetOptions(d.GetOptions().unwrap_or_default() | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
        d.Show(owner.map(|h| HWND(h as *mut _))).ok()?;
        let item = d.GetResult().ok()?;
        let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}
