//! El menú contextual completo de Windows (el de «Mostrar más opciones»: 7-Zip, Git, antivirus,
//! «Enviar a»…) y arrastrar archivos hacia otras aplicaciones.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, HWND, LPARAM, LRESULT, POINT, S_OK, WPARAM};
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::{DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_MOVE, DoDragDrop, IDropSource, IDropSource_Impl, OleFlushClipboard, OleInitialize};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    CMF_EXPLORE, CMF_NORMAL, CMIC_MASK_PTINVOKE, CMINVOKECOMMANDINFO, CMINVOKECOMMANDINFOEX, IContextMenu, IContextMenu3, ILFree,
    IShellFolder, SHBindToParent, SHParseDisplayName,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, MSG, PM_REMOVE, PeekMessageW,
    PostMessageW, RegisterClassW, SW_SHOWNORMAL, SetForegroundWindow, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx, TranslateMessage, WINDOW_EX_STYLE,
    WM_DRAWITEM, WM_INITMENUPOPUP, WM_MEASUREITEM, WM_MENUCHAR, WM_NULL, WNDCLASSW, WS_POPUP,
};
use windows::core::{BOOL, HRESULT, Interface, PCSTR, PCWSTR, implement};

use super::wide::wide;

/// PIDL de cada ruta, liberados al salir.
struct Pidls(Vec<*mut ITEMIDLIST>);

impl Drop for Pidls {
    fn drop(&mut self) {
        for &p in &self.0 {
            unsafe { ILFree(Some(p)) };
        }
    }
}

/// La carpeta que contiene los elementos y el id de cada uno dentro de ella. Todos tienen que
/// estar en la misma carpeta (los demás se descartan).
unsafe fn parent_and_children(paths: &[PathBuf]) -> Result<(Pidls, IShellFolder, Vec<*const ITEMIDLIST>), String> {
    unsafe {
        let first_parent = paths.first().and_then(|p| p.parent()).map(|p| p.to_path_buf());
        let mut pidls = Pidls(Vec::new());
        for p in paths.iter().filter(|p| p.parent().map(|x| x.to_path_buf()) == first_parent) {
            let w = wide(p);
            let mut pidl = std::ptr::null_mut();
            SHParseDisplayName(PCWSTR(w.as_ptr()), None, &mut pidl, 0, None).map_err(|e| format!("No se encuentra {}: {e}", p.display()))?;
            pidls.0.push(pidl);
        }
        if pidls.0.is_empty() {
            return Err("Nada seleccionado".into());
        }
        let mut children = Vec::new();
        let mut folder: Option<IShellFolder> = None;
        for &p in &pidls.0 {
            let mut child: *mut ITEMIDLIST = std::ptr::null_mut();
            let f: IShellFolder = SHBindToParent(p, Some(&mut child)).map_err(|e| e.to_string())?;
            folder.get_or_insert(f);
            children.push(child as *const ITEMIDLIST);
        }
        Ok((pidls, folder.unwrap(), children))
    }
}

// --- Menú contextual ---

thread_local! {
    static MENU3: std::cell::RefCell<Option<IContextMenu3>> = const { std::cell::RefCell::new(None) };
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        // Los submenús «Enviar a», «Abrir con» y los iconos se rellenan al abrirse: hay que
        // pasarle esos mensajes al menú del shell.
        if matches!(msg, WM_INITMENUPOPUP | WM_DRAWITEM | WM_MEASUREITEM | WM_MENUCHAR) {
            let handled = MENU3.with(|m| {
                m.borrow().as_ref().and_then(|cm| {
                    let mut res = LRESULT(0);
                    cm.HandleMenuMsg2(msg, w, l, Some(&mut res)).ok().map(|_| res)
                })
            });
            if let Some(r) = handled {
                return r;
            }
        }
        DefWindowProcW(h, msg, w, l)
    }
}

fn hidden_window() -> Option<HWND> {
    static REGISTERED: AtomicBool = AtomicBool::new(false);
    let class = wide("ExploradorMenuShell");
    unsafe {
        let inst = GetModuleHandleW(None).ok()?;
        if !REGISTERED.swap(true, Ordering::SeqCst) {
            let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst.into(), lpszClassName: PCWSTR(class.as_ptr()), ..Default::default() };
            RegisterClassW(&wc);
        }
        CreateWindowExW(WINDOW_EX_STYLE(0), PCWSTR(class.as_ptr()), PCWSTR(class.as_ptr()), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst.into()), None).ok()
    }
}

/// Abre el menú de Windows de estos elementos donde está el ratón. En su propio hilo: el menú
/// es modal y no debe parar la ventana.
pub fn context_menu(paths: Vec<PathBuf>, done: impl FnOnce(Result<(), String>) + Send + 'static) {
    let _ = std::thread::Builder::new().name("menu shell".into()).spawn(move || {
        unsafe {
            let _ = OleInitialize(None);
        }
        let r = unsafe { run_menu(&paths) };
        done(r);
    });
}

unsafe fn run_menu(paths: &[PathBuf]) -> Result<(), String> {
    unsafe {
        let (_pidls, folder, children) = parent_and_children(paths)?;
        let hwnd = hidden_window().ok_or("No se pudo crear la ventana del menú")?;
        let cm: IContextMenu = folder.GetUIObjectOf(hwnd, &children, None).map_err(|e| e.to_string())?;
        let menu = CreatePopupMenu().map_err(|e| e.to_string())?;
        let _ = cm.QueryContextMenu(menu, 0, 1, 0x7FFF, CMF_NORMAL | CMF_EXPLORE);
        MENU3.with(|m| *m.borrow_mut() = cm.cast::<IContextMenu3>().ok());
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenuEx(menu, (TPM_RETURNCMD | TPM_RIGHTBUTTON).0, pt.x, pt.y, hwnd, None).0;
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let mut result = Ok(());
        if cmd > 0 {
            let verb = (cmd - 1) as usize;
            let info = CMINVOKECOMMANDINFOEX {
                cbSize: std::mem::size_of::<CMINVOKECOMMANDINFOEX>() as u32,
                fMask: 0x4000 /* CMIC_MASK_UNICODE */ | CMIC_MASK_PTINVOKE,
                hwnd,
                lpVerb: PCSTR(verb as *const u8),
                lpVerbW: PCWSTR(verb as *const u16),
                nShow: SW_SHOWNORMAL.0,
                ptInvoke: pt,
                ..Default::default()
            };
            result = cm.InvokeCommand(&info as *const _ as *const CMINVOKECOMMANDINFO).map_err(|e| e.message().to_string());
            // «Copiar» o «Cortar» del menú dejan un objeto en el portapapeles que vive en este
            // hilo: se vuelca para que siga ahí cuando el hilo termine.
            let _ = OleFlushClipboard();
            // Algunas extensiones terminan su trabajo con mensajes de esta ventana.
            let until = std::time::Instant::now() + std::time::Duration::from_millis(600);
            let mut msg = MSG::default();
            while std::time::Instant::now() < until {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        }
        MENU3.with(|m| *m.borrow_mut() = None);
        let _ = DestroyMenu(menu);
        let _ = DestroyWindow(hwnd);
        result
    }
}

/// Ejecuta un verbo del menú de Windows por su nombre («setdesktopwallpaper», «rotate90»,
/// «Windows.ModernShare»…) sobre estos elementos, sin enseñar el menú. En su propio hilo.
pub fn invoke_verb(paths: Vec<PathBuf>, verb: &'static str, done: impl FnOnce(Result<(), String>) + Send + 'static) {
    let _ = std::thread::Builder::new().name("verbo shell".into()).spawn(move || {
        unsafe {
            let _ = OleInitialize(None);
        }
        done(unsafe { run_verb(&paths, verb) });
    });
}

pub(crate) unsafe fn run_verb(paths: &[PathBuf], verb: &str) -> Result<(), String> {
    unsafe {
        let (_pidls, folder, children) = parent_and_children(paths)?;
        let hwnd = hidden_window().ok_or("No se pudo crear la ventana")?;
        let cm: IContextMenu = folder.GetUIObjectOf(hwnd, &children, None).map_err(|e| e.to_string())?;
        let menu = CreatePopupMenu().map_err(|e| e.to_string())?;
        let _ = cm.QueryContextMenu(menu, 0, 1, 0x7FFF, CMF_NORMAL | CMF_EXPLORE);
        let a: Vec<u8> = verb.bytes().chain(std::iter::once(0)).collect();
        let w = wide(verb);
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let info = CMINVOKECOMMANDINFOEX {
            cbSize: std::mem::size_of::<CMINVOKECOMMANDINFOEX>() as u32,
            fMask: 0x4000 /* CMIC_MASK_UNICODE */,
            hwnd,
            lpVerb: PCSTR(a.as_ptr()),
            lpVerbW: PCWSTR(w.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ptInvoke: pt,
            ..Default::default()
        };
        let result = cm.InvokeCommand(&info as *const _ as *const CMINVOKECOMMANDINFO).map_err(|e| e.message().to_string());
        // Girar, compartir y el fondo terminan con mensajes de esta ventana.
        let until = std::time::Instant::now() + std::time::Duration::from_millis(if verb.contains("Share") { 4000 } else { 800 });
        let mut msg = MSG::default();
        while std::time::Instant::now() < until {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        let _ = DestroyMenu(menu);
        let _ = DestroyWindow(hwnd);
        result
    }
}

#[cfg(test)]
mod tests {
    /// Girar con el verbo de Windows cambia la imagen (ancho y alto se intercambian).
    #[test]
    #[ignore]
    fn girar_imagen() {
        let dir = std::env::temp_dir().join("lince-girar");
        let _ = std::fs::create_dir_all(&dir);
        let src = std::env::var("LINCE_TEST_IMG").expect("LINCE_TEST_IMG");
        let p = dir.join("prueba.png");
        std::fs::copy(src, &p).unwrap();
        let before = std::fs::read(&p).unwrap();
        unsafe {
            let _ = windows::Win32::System::Ole::OleInitialize(None);
            let r = super::run_verb(&[p.clone()], "rotate90");
            eprintln!("rotate90: {r:?}");
        }
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let after = std::fs::read(&p).unwrap();
        eprintln!("w/h antes {:?} después {:?}", &before[16..24], &after[16..24]);
        assert_ne!(before, after);
    }
}

// --- Arrastrar hacia otras aplicaciones ---

#[implement(IDropSource)]
struct DropSource;

impl IDropSource_Impl for DropSource_Impl {
    fn QueryContinueDrag(&self, escape: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        if escape.as_bool() {
            DRAGDROP_S_CANCEL
        } else if keys.0 & MK_LBUTTON.0 == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }

    fn GiveFeedback(&self, _effect: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

/// Empieza a arrastrar estos archivos (se llama con el botón pulsado, desde el hilo de la
/// ventana, que ya tiene OLE iniciado). Vuelve cuando se suelta. Devuelve si se soltaron en algún
/// sitio que los aceptó.
pub fn drag_out(paths: &[PathBuf]) -> bool {
    unsafe {
        let _ = OleInitialize(None);
        let Ok((_pidls, folder, children)) = parent_and_children(paths) else { return false };
        let Ok(data) = folder.GetUIObjectOf::<IDataObject>(HWND::default(), &children, None) else { return false };
        let source: IDropSource = DropSource.into();
        let mut effect = DROPEFFECT(0);
        let r = DoDragDrop(&data, &source, DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK, &mut effect);
        r == DRAGDROP_S_DROP && effect.0 != 0
    }
}

/// Como [`drag_out`], pero con archivos de carpetas distintas (el estante): el shell arma los
/// datos del arrastre a partir de la lista completa de rutas.
pub fn drag_out_any(paths: &[PathBuf]) -> bool {
    use windows::Win32::UI::Shell::{BHID_DataObject, IShellItemArray, SHCreateShellItemArrayFromIDLists};
    unsafe {
        let _ = OleInitialize(None);
        let mut pidls = Pidls(Vec::new());
        for p in paths {
            let w = wide(p);
            let mut pidl = std::ptr::null_mut();
            if SHParseDisplayName(PCWSTR(w.as_ptr()), None, &mut pidl, 0, None).is_ok() {
                pidls.0.push(pidl);
            }
        }
        if pidls.0.is_empty() {
            return false;
        }
        let list: Vec<*const ITEMIDLIST> = pidls.0.iter().map(|&p| p as *const _).collect();
        let Ok(items): Result<IShellItemArray, _> = SHCreateShellItemArrayFromIDLists(&list) else { return false };
        let Ok(data) = items.BindToHandler::<_, IDataObject>(None, &BHID_DataObject) else { return false };
        let source: IDropSource = DropSource.into();
        let mut effect = DROPEFFECT(0);
        let r = DoDragDrop(&data, &source, DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK, &mut effect);
        r == DRAGDROP_S_DROP && effect.0 != 0
    }
}
