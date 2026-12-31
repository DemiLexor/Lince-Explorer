//! Reproductor de vídeo y audio de la vista rápida, con el de Windows (Media Foundation, MFPlay):
//! los mismos formatos que la app Películas y TV, con sonido y aceleración por hardware. El vídeo
//! se pinta en una ventana hija colocada encima del hueco de la vista rápida; los controles los
//! dibuja la interfaz debajo.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, HBRUSH};
use windows::Win32::Media::MediaFoundation::{
    IMFPMediaPlayer, MFP_MEDIAPLAYER_STATE_PLAYING, MFP_OPTION_NONE, MFPCreateMediaPlayer,
};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWL_STYLE, GetWindowLongPtrW, HMENU, MoveWindow, RegisterClassW, SW_HIDE, SW_SHOWNA,
    SetWindowLongPtrW, ShowWindow, WINDOW_EX_STYLE, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
};
use windows::core::{GUID, PCWSTR, w};

use super::wide::wide;

/// La posición en unidades de 100 ns (`MFP_POSITIONTYPE_100NS` es GUID_NULL).
const POS_100NS: GUID = GUID::zeroed();

pub struct Player {
    player: IMFPMediaPlayer,
    child: HWND,
    pub path: PathBuf,
    /// Dónde está la ventana hija (píxeles de la ventana principal): para no moverla en balde.
    placed: Option<[i32; 4]>,
}

/// Un clic en el vídeo (la ventana hija se lo queda; la interfaz lo recoge en el siguiente fotograma).
pub static CLICKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

extern "system" fn wndproc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{GetParent, WM_LBUTTONUP};
    if msg == WM_LBUTTONUP {
        CLICKED.store(true, std::sync::atomic::Ordering::Relaxed);
        // Que la ventana principal pinte un fotograma y lo vea.
        unsafe {
            if let Ok(p) = GetParent(h) {
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(p), None, false);
            }
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(h, msg, w, l) }
}

fn register_class() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: GetModuleHandleW(None).unwrap_or_default().into(),
            lpszClassName: w!("ExploradorVideo"),
            hbrBackground: HBRUSH(CreateSolidBrush(COLORREF(0)).0),
            ..Default::default()
        };
        RegisterClassW(&wc);
    });
}

impl Player {
    /// Abre `path` y empieza a reproducirlo. `parent` es la ventana principal; debe llamarse desde
    /// su hilo (MFPlay manda sus avisos por el bucle de mensajes de quien lo crea).
    pub fn open(parent: isize, path: &Path) -> Result<Player, String> {
        register_class();
        let parent = HWND(parent as *mut _);
        unsafe {
            // Que la ventana principal (OpenGL) no pinte encima del vídeo.
            let style = GetWindowLongPtrW(parent, GWL_STYLE);
            if style & WS_CLIPCHILDREN.0 as isize == 0 {
                SetWindowLongPtrW(parent, GWL_STYLE, style | WS_CLIPCHILDREN.0 as isize);
            }
            let child = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("ExploradorVideo"),
                PCWSTR::null(),
                WS_CHILD | WS_CLIPSIBLINGS,
                0,
                0,
                16,
                16,
                Some(parent),
                Some(HMENU::default()),
                None,
                None,
            )
            .map_err(|e| e.message())?;
            let url = wide(path);
            let mut player: Option<IMFPMediaPlayer> = None;
            if let Err(e) = MFPCreateMediaPlayer(PCWSTR(url.as_ptr()), true, MFP_OPTION_NONE, None, Some(child), Some(&mut player)) {
                let _ = DestroyWindow(child);
                return Err(e.message());
            }
            let Some(player) = player else {
                let _ = DestroyWindow(child);
                return Err("No se pudo crear el reproductor".into());
            };
            let _ = player.SetBorderColor(COLORREF(0));
            Ok(Player { player, child, path: path.to_path_buf(), placed: None })
        }
    }

    /// Coloca el vídeo (en píxeles de la ventana principal); `None` lo esconde.
    pub fn place(&mut self, r: Option<[i32; 4]>) {
        if r == self.placed {
            return;
        }
        self.placed = r;
        unsafe {
            match r {
                Some([x, y, w, h]) => {
                    let _ = MoveWindow(self.child, x, y, w.max(1), h.max(1), true);
                    let _ = ShowWindow(self.child, SW_SHOWNA);
                    let _ = self.player.UpdateVideo();
                }
                None => {
                    let _ = ShowWindow(self.child, SW_HIDE);
                }
            }
        }
    }

    pub fn is_playing(&self) -> bool {
        unsafe { self.player.GetState().is_ok_and(|s| s == MFP_MEDIAPLAYER_STATE_PLAYING) }
    }

    pub fn toggle(&self) {
        unsafe {
            let _ = if self.is_playing() { self.player.Pause() } else { self.player.Play() };
        }
    }

    /// Posición y duración en milisegundos (la duración, cuando ya se sabe).
    pub fn times(&self) -> (u64, Option<u64>) {
        unsafe {
            let pos = self.player.GetPosition(&POS_100NS).ok().and_then(|v| i64::try_from(&v).ok()).unwrap_or(0).max(0) as u64 / 10_000;
            let dur = self.player.GetDuration(&POS_100NS).ok().and_then(|v| u64::try_from(&v).ok()).map(|d| d / 10_000).filter(|&d| d > 0);
            (pos, dur)
        }
    }

    pub fn seek(&self, ms: u64) {
        let v = PROPVARIANT::from((ms * 10_000) as i64);
        unsafe {
            let _ = self.player.SetPosition(&POS_100NS, &v);
        }
    }

    pub fn volume(&self) -> f32 {
        unsafe { self.player.GetVolume().unwrap_or(1.0) }
    }

    pub fn set_volume(&self, v: f32) {
        unsafe {
            let _ = self.player.SetVolume(v.clamp(0.0, 1.0));
        }
    }

    pub fn muted(&self) -> bool {
        unsafe { self.player.GetMute().is_ok_and(|b| b.as_bool()) }
    }

    pub fn set_muted(&self, m: bool) {
        unsafe {
            let _ = self.player.SetMute(m);
        }
    }

    /// Tamaño del vídeo (sin vídeo: audio solo, o aún cargando).
    pub fn video_size(&self) -> Option<(u32, u32)> {
        let mut s = SIZE::default();
        unsafe {
            self.player.GetNativeVideoSize(Some(&mut s), None).ok()?;
        }
        (s.cx > 0 && s.cy > 0).then_some((s.cx as u32, s.cy as u32))
    }

    /// ¿Tiene imagen? (`None` mientras se abre.)
    pub fn has_video(&self) -> Option<bool> {
        unsafe {
            let item = self.player.GetMediaItem().ok()?;
            let mut v = windows::core::BOOL(0);
            item.HasVideo(Some(&mut v), None).ok()?;
            Some(v.as_bool())
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        unsafe {
            let _ = self.player.Shutdown();
            let _ = DestroyWindow(self.child);
        }
    }
}

pub fn is_audio(ext: &str) -> bool {
    matches!(ext, "mp3" | "wav" | "wma" | "m4a" | "aac" | "flac" | "ogg" | "opus" | "aiff" | "aif" | "alac" | "amr" | "3ga")
}
