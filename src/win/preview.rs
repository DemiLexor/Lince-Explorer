//! Vista previa: imagen grande, fotogramas de vídeo (Media Foundation), primeras líneas de los
//! archivos de texto y propiedades del shell (dimensiones, duración, cámara, artista…).
//! Corre en un hilo COM propio; cada «hueco» (panel, vista rápida, ratón encima) solo se queda
//! con la última petición: si el usuario pasa a otro archivo, el trabajo viejo se abandona.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crossbeam_channel::{Receiver, Sender, unbounded};
use windows::Win32::Foundation::{PROPERTYKEY, SIZE};
use windows::Win32::Graphics::Gdi::{DeleteObject, HGDIOBJ};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::Storage::EnhancedStorage::*;
use windows::Win32::System::Com::{CoTaskMemFree, StructuredStorage::PROPVARIANT};
use windows::Win32::UI::Shell::PropertiesSystem::{GPS_BESTEFFORT, IPropertyStore, PDFF_DEFAULT, PSFormatForDisplayAlloc, SHGetPropertyStoreFromParsingName};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_RESIZETOFIT};
use windows::core::{GUID, PCWSTR};

use super::wide::wide;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    /// El panel de la derecha.
    Panel,
    /// La vista rápida con Espacio.
    Look,
    /// El vídeo bajo el ratón.
    Hover,
    /// El segundo archivo al comparar dos en la vista rápida.
    Look2,
}

impl Slot {
    fn index(self) -> usize {
        self as usize
    }
}

pub struct Frame {
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
}

#[derive(Clone)]
pub struct PreviewReq {
    pub slot: Slot,
    pub path: PathBuf,
    /// Lado de la imagen principal (0 = sin imagen).
    pub image_px: i32,
    /// Fotogramas de vídeo a sacar (0 = ninguno) y su lado máximo.
    pub frames: usize,
    pub frame_px: usize,
    pub text: bool,
    pub props: bool,
}

pub enum PreviewMsg {
    Image { slot: Slot, path: PathBuf, frame: Frame },
    Frame { slot: Slot, path: PathBuf, index: usize, total: usize, frame: Frame },
    /// Una página de un PDF.
    Page { slot: Slot, path: PathBuf, index: usize, total: usize, frame: Frame },
    Duration { slot: Slot, path: PathBuf, ms: u64 },
    Text { slot: Slot, path: PathBuf, text: String },
    Props { slot: Slot, path: PathBuf, props: Vec<(String, String)> },
    Done { slot: Slot, path: PathBuf },
}

pub struct PreviewWorker {
    tx: Sender<(u64, PreviewReq)>,
    pub rx: Receiver<PreviewMsg>,
    latest: Arc<[AtomicU64; 4]>,
    next: AtomicU64,
}

pub fn is_video(ext: &str) -> bool {
    matches!(ext, "mp4" | "mkv" | "mov" | "avi" | "wmv" | "webm" | "m4v" | "mpg" | "mpeg" | "ts" | "mts" | "m2ts" | "3gp" | "flv")
}

pub fn is_text(ext: &str) -> bool {
    matches!(
        ext,
        "txt" | "md" | "log" | "ini" | "cfg" | "conf" | "json" | "toml" | "yaml" | "yml" | "xml" | "csv" | "tsv"
            | "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "html" | "htm" | "css" | "scss" | "c" | "h" | "cpp" | "hpp"
            | "cs" | "java" | "kt" | "go" | "rb" | "php" | "sh" | "ps1" | "bat" | "cmd" | "sql" | "lua" | "swift"
            | "gitignore" | "env" | "srt" | "vtt" | "lock" | "gradle" | "properties" | "reg"
            | "cc" | "cxx" | "dart" | "scala" | "less" | "psm1" | "bash" | "zsh" | "xaml" | "csproj" | "vcxproj" | "plist"
    )
}

impl PreviewWorker {
    pub fn start(repaint: impl Fn() + Send + Sync + 'static) -> Self {
        let (tx, rx_req) = unbounded::<(u64, PreviewReq)>();
        let (res_tx, rx) = unbounded::<PreviewMsg>();
        let latest: Arc<[AtomicU64; 4]> = Arc::new([AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)]);
        let lat = latest.clone();
        std::thread::Builder::new()
            .name("vista previa".into())
            .spawn(move || {
                unsafe {
                    let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
                    let _ = MFStartup(MF_VERSION, MFSTARTUP_FULL);
                }
                let mut queue: Vec<(u64, PreviewReq)> = Vec::new();
                loop {
                    if queue.is_empty() {
                        match rx_req.recv() {
                            Ok(r) => queue.push(r),
                            Err(_) => return,
                        }
                    }
                    queue.extend(rx_req.try_iter());
                    // Solo vale lo último de cada hueco; el panel y la vista rápida van primero.
                    queue.retain(|(id, r)| lat[r.slot.index()].load(Ordering::Relaxed) == *id);
                    queue.sort_by_key(|(_, r)| if r.slot == Slot::Hover { 1 } else { 0 });
                    if queue.is_empty() {
                        continue;
                    }
                    let (id, req) = queue.remove(0);
                    let alive = || lat[req.slot.index()].load(Ordering::Relaxed) == id;
                    let send = |m: PreviewMsg| {
                        let _ = res_tx.send(m);
                        repaint();
                    };
                    run(&req, &alive, &send);
                    send(PreviewMsg::Done { slot: req.slot, path: req.path.clone() });
                }
            })
            .expect("hilo de vista previa");
        PreviewWorker { tx, rx, latest, next: AtomicU64::new(1) }
    }

    pub fn request(&self, req: PreviewReq) {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        self.latest[req.slot.index()].store(id, Ordering::Relaxed);
        let _ = self.tx.send((id, req));
    }

    /// Deja de trabajar para ese hueco (el ratón salió del vídeo, se cerró la vista rápida).
    pub fn cancel(&self, slot: Slot) {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        self.latest[slot.index()].store(id, Ordering::Relaxed);
    }
}

fn run(req: &PreviewReq, alive: &dyn Fn() -> bool, send: &dyn Fn(PreviewMsg)) {
    let virt = &req.path;
    // Dentro de un comprimido: las carpetas se ven como lista y los archivos (no enormes) se
    // extraen a un temporal para verlos como cualquier otro. Los mensajes llevan la ruta virtual.
    if crate::archive::is_inside(virt) {
        if let Some(text) = crate::archive::listing_text(virt).filter(|_| req.text) {
            send(PreviewMsg::Text { slot: req.slot, path: virt.clone(), text });
            return;
        }
        let Ok(real) = crate::archive::materialize(virt, 256 << 20) else { return };
        return run_at(&PreviewReq { path: real, ..req.clone() }, virt, alive, send);
    }
    run_at(req, virt, alive, send)
}

fn run_at(req: &PreviewReq, virt: &PathBuf, alive: &dyn Fn() -> bool, send: &dyn Fn(PreviewMsg)) {
    let path = &req.path;
    let ext = crate::core::entry::ext_of(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    let font = req.image_px > 0 && super::fontview::is_font(&ext);
    // Un comprimido no se le pasa al shell (miniatura ni propiedades): Windows (o el compresor que
    // haya instalado) lo abre como carpeta para eso, lo que en un .zip grande tarda, puede enseñar
    // su propia ventana de progreso y hace parpadear la nuestra. Lo de dentro ya lo lista Lince.
    let archive = crate::archive::is_archive_path(path) && !path.is_dir();
    if font && let Some(frame) = super::fontview::render(path, req.image_px.min(1000)) {
        // Una hoja de muestra de la fuente, sin instalarla.
        send(PreviewMsg::Image { slot: req.slot, path: virt.clone(), frame });
    } else if req.image_px > 0
        && !archive
        && let Some(frame) = shell_image(path, req.image_px)
    {
        send(PreviewMsg::Image { slot: req.slot, path: virt.clone(), frame });
    }
    if !alive() {
        return;
    }
    if req.props && !archive {
        let mut props = properties(path);
        if virt != path {
            // La fecha de creación sería la del temporal extraído, no la del archivo.
            props.retain(|(k, _)| k != "Creado");
        }
        send(PreviewMsg::Props { slot: req.slot, path: virt.clone(), props });
    }
    if req.text && is_text(&ext)
        && let Some(text) = read_text(path)
    {
        send(PreviewMsg::Text { slot: req.slot, path: virt.clone(), text });
    } else if req.text
        && matches!(ext.as_str(), "docx" | "xlsx" | "pptx" | "odt" | "ods" | "odp")
        && let Some(text) = crate::search::advanced::office_text(path, 20_000)
    {
        // Word, Excel y PowerPoint: su texto.
        send(PreviewMsg::Text { slot: req.slot, path: virt.clone(), text });
    } else if req.text
        && crate::archive::is_archive_path(path)
        && let Some(text) = crate::archive::listing_text(path)
    {
        // Lo que hay dentro de un comprimido, como texto.
        send(PreviewMsg::Text { slot: req.slot, path: virt.clone(), text });
    }
    if req.text
        && path.is_dir()
        && let Some(text) = folder_listing(path, 200)
    {
        send(PreviewMsg::Text { slot: req.slot, path: virt.clone(), text });
    }
    if req.image_px > 0 && ext == "pdf" && alive() {
        let (slot, p) = (req.slot, virt.clone());
        let max = if req.image_px > 1000 { 80 } else { 25 };
        crate::win::pdf::pages(path, req.image_px as u32, max, alive, &mut |index, total, frame| {
            send(PreviewMsg::Page { slot, path: p.clone(), index, total, frame });
        });
    }
    if req.image_px > 0 && super::model3d::is_model(&ext) && alive() {
        // Un modelo 3D: vueltas alrededor, como los fotogramas de un vídeo.
        let (n, size) = match req.slot {
            Slot::Hover => (12, 300),
            Slot::Panel => (24, 520),
            Slot::Look => (36, 900),
            Slot::Look2 => (12, 600),
        };
        let (slot, p) = (req.slot, virt.clone());
        super::model3d::frames(path, n, size, alive, &mut |index, total, frame| {
            send(PreviewMsg::Frame { slot, path: p.clone(), index, total, frame });
        });
    }
    if req.frames > 0 && is_video(&ext) && alive() {
        let slot = req.slot;
        let p = virt.clone();
        if let Some(ms) = video_frames(path, req.frames, req.frame_px, alive, &mut |index, total, frame| {
            send(PreviewMsg::Frame { slot, path: p.clone(), index, total, frame });
        }) {
            send(PreviewMsg::Duration { slot: req.slot, path: virt.clone(), ms });
        }
    }
}

/// Lo que hay dentro de una carpeta, como texto: carpetas primero y en orden natural.
fn folder_listing(dir: &Path, max: usize) -> Option<String> {
    use crate::core::entry::ATTR_HIDDEN;
    let mut items: Vec<(bool, String)> = Vec::new();
    let mut total = 0usize;
    super::listing::for_each_raw(dir, |d| {
        let e = super::listing::entry_from(d);
        if e.attrs & ATTR_HIDDEN == 0 && !e.name.starts_with('.') {
            total += 1;
            if items.len() < 5000 {
                items.push((e.is_dir(), e.name.to_string()));
            }
        }
        true
    })
    .ok()?;
    if total == 0 {
        return Some("Carpeta vacía".into());
    }
    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| crate::core::natsort::natural_cmp(&a.1, &b.1)));
    let mut out = String::new();
    for (dir, name) in items.iter().take(max) {
        out.push_str(name);
        out.push_str(if *dir { "\\\n" } else { "\n" });
    }
    if total > max {
        out.push_str(&format!("… y {} más\n", total - max));
    }
    Some(out)
}

/// La imagen que el shell sabe dar de un archivo (foto a buen tamaño, primera página de un PDF,
/// fotograma de un vídeo o, si no, su icono).
pub fn shell_image(path: &Path, px: i32) -> Option<Frame> {
    let w = wide(path);
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None).ok()?;
        let bmp = f.GetImage(SIZE { cx: px, cy: px }, SIIGBF_RESIZETOFIT).ok()?;
        let r = super::icons::bitmap_rgba(bmp);
        let _ = DeleteObject(HGDIOBJ(bmp.0));
        let (size, mut rgba, premul) = r?;
        if premul {
            unpremultiply(&mut rgba);
        }
        Some(Frame { size, rgba })
    }
}

fn unpremultiply(px: &mut [u8]) {
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
}

fn read_text(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(super::wide::long_path(path)).ok()?;
    let mut buf = vec![0u8; 48 * 1024];
    let n = f.read(&mut buf).ok()?;
    buf.truncate(n);
    // Binario disfrazado: no se enseña.
    if buf.iter().take(4096).filter(|&&b| b == 0).count() > 4 {
        return None;
    }
    let text = if buf.starts_with(&[0xFF, 0xFE]) {
        let u: Vec<u16> = buf[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&u)
    } else {
        String::from_utf8_lossy(buf.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&buf)).into_owned()
    };
    let mut out = String::new();
    for (k, line) in text.lines().enumerate() {
        if k >= 300 {
            out.push('…');
            break;
        }
        out.push_str(&line.replace('\t', "    "));
        out.push('\n');
    }
    Some(out)
}

/// Propiedades del shell con nombre en español, ya formateadas como las muestra Windows.
fn properties(path: &Path) -> Vec<(String, String)> {
    let keys: [(&str, PROPERTYKEY); 14] = [
        ("Dimensiones", PKEY_Image_Dimensions),
        ("Duración", PKEY_Media_Duration),
        ("Ancho del vídeo", PKEY_Video_FrameWidth),
        ("Alto del vídeo", PKEY_Video_FrameHeight),
        ("Fotogramas/s", PKEY_Video_FrameRate),
        ("Tasa de bits", PKEY_Video_TotalBitrate),
        ("Tasa de audio", PKEY_Audio_EncodingBitrate),
        ("Título", PKEY_Title),
        ("Artista", PKEY_Music_Artist),
        ("Álbum", PKEY_Music_AlbumTitle),
        ("Autor", PKEY_Author),
        ("Páginas", PKEY_Document_PageCount),
        ("Cámara", PKEY_Photo_CameraModel),
        ("Fecha de la foto", PKEY_Photo_DateTaken),
    ];
    let mut out = Vec::new();
    let w = wide(path);
    unsafe {
        let Ok(store) = SHGetPropertyStoreFromParsingName::<_, _, IPropertyStore>(PCWSTR(w.as_ptr()), None, GPS_BESTEFFORT) else {
            return out;
        };
        let mut push = |label: &str, key: &PROPERTYKEY| {
            if let Ok(pv) = store.GetValue(key)
                && let Ok(s) = PSFormatForDisplayAlloc(key, &pv, PDFF_DEFAULT)
            {
                let txt = s.to_string().unwrap_or_default();
                CoTaskMemFree(Some(s.0 as *const _));
                // Windows mete marcas de dirección del texto (LRM/RLM) en las fechas.
                let txt: String = txt.chars().filter(|c| !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}' | '\u{202c}')).collect();
                let txt = txt.trim().to_string();
                if !txt.is_empty() {
                    out.push((label.to_string(), txt));
                }
            }
        };
        push("Creado", &PKEY_DateCreated);
        for (label, key) in &keys {
            push(label, key);
        }
    }
    // Ancho y alto del vídeo en una línea.
    let wv = out.iter().position(|(l, _)| l == "Ancho del vídeo");
    let hv = out.iter().position(|(l, _)| l == "Alto del vídeo");
    if let (Some(a), Some(b)) = (wv, hv) {
        let v = format!("{} × {}", out[a].1, out[b].1);
        out[a] = ("Resolución".into(), v);
        out.remove(b);
    }
    out
}

/// Saca `n` fotogramas repartidos por el vídeo, reducidos a `max_side`. Devuelve la duración.
fn video_frames(path: &Path, n: usize, max_side: usize, alive: &dyn Fn() -> bool, on_frame: &mut dyn FnMut(usize, usize, Frame)) -> Option<u64> {
    let w = wide(path);
    unsafe {
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 2).ok()?;
        let attrs = attrs?;
        attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1).ok()?;
        let reader = MFCreateSourceReaderFromURL(PCWSTR(w.as_ptr()), &attrs).ok()?;
        let vs = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        let _ = reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
        reader.SetStreamSelection(vs, true).ok()?;
        let mt = MFCreateMediaType().ok()?;
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).ok()?;
        mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).ok()?;
        reader.SetCurrentMediaType(vs, None, &mt).ok()?;
        let cur = reader.GetCurrentMediaType(vs).ok()?;
        let fs = cur.GetUINT64(&MF_MT_FRAME_SIZE).ok()?;
        let (fw, fh) = ((fs >> 32) as usize, (fs & 0xFFFF_FFFF) as usize);
        if fw == 0 || fh == 0 {
            return None;
        }
        let stride = cur.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|s| s as i32).unwrap_or((fw * 4) as i32);
        let dur = reader
            .GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)
            .ok()
            .and_then(|pv| u64::try_from(&pv).ok())
            .unwrap_or(0); // en unidades de 100 ns
        for k in 0..n {
            if !alive() {
                break;
            }
            // Repartidos por el vídeo, sin el principio ni el final (suelen ser negro o títulos).
            let pos = if dur > 0 { dur / 20 + (dur * 9 / 10) * k as u64 / n.max(1) as u64 } else { 0 };
            if k > 0 || pos > 0 {
                let pv = PROPVARIANT::from(pos as i64);
                if reader.SetCurrentPosition(&GUID::zeroed(), &pv).is_err() {
                    break;
                }
            }
            let mut got = None;
            for _ in 0..30 {
                let mut flags = 0u32;
                let mut sample: Option<IMFSample> = None;
                if reader.ReadSample(vs, 0, None, Some(&mut flags), None, Some(&mut sample)).is_err() {
                    break;
                }
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    break;
                }
                if let Some(s) = sample {
                    got = Some(s);
                    break;
                }
            }
            let Some(sample) = got else { break };
            let Ok(buf) = sample.ConvertToContiguousBuffer() else { break };
            let mut ptr = std::ptr::null_mut();
            let mut len = 0u32;
            if buf.Lock(&mut ptr, None, Some(&mut len)).is_err() {
                break;
            }
            let data = std::slice::from_raw_parts(ptr, len as usize);
            let pitch = (stride.unsigned_abs() as usize).max(fw * 4);
            let frame = if data.len() >= pitch * fh { Some(downscale_bgrx(data, fw, fh, pitch, stride < 0, max_side)) } else { None };
            let _ = buf.Unlock();
            match frame {
                Some(f) => on_frame(k, n, f),
                None => break,
            }
        }
        Some(dur / 10_000)
    }
}

/// BGRX → RGBA reducido con media de cajas (nítido y rápido).
fn downscale_bgrx(src: &[u8], w: usize, h: usize, pitch: usize, bottom_up: bool, max_side: usize) -> Frame {
    let scale = (max_side as f32 / w.max(h) as f32).min(1.0);
    let (dw, dh) = (((w as f32 * scale).round() as usize).max(1), ((h as f32 * scale).round() as usize).max(1));
    let mut out = vec![0u8; dw * dh * 4];
    for y in 0..dh {
        let y0 = y * h / dh;
        let y1 = ((y + 1) * h / dh).max(y0 + 1);
        for x in 0..dw {
            let x0 = x * w / dw;
            let x1 = ((x + 1) * w / dw).max(x0 + 1);
            let (mut r, mut g, mut b, mut c) = (0u32, 0u32, 0u32, 0u32);
            // Como mucho 4×4 muestras por píxel: basta para que no salga dentado.
            let sy = ((y1 - y0) / 4).max(1);
            let sx = ((x1 - x0) / 4).max(1);
            let mut yy = y0;
            while yy < y1 {
                let row = if bottom_up { h - 1 - yy } else { yy };
                let mut xx = x0;
                while xx < x1 {
                    let i = row * pitch + xx * 4;
                    b += src[i] as u32;
                    g += src[i + 1] as u32;
                    r += src[i + 2] as u32;
                    c += 1;
                    xx += sx;
                }
                yy += sy;
            }
            let o = (y * dw + x) * 4;
            out[o] = (r / c) as u8;
            out[o + 1] = (g / c) as u8;
            out[o + 2] = (b / c) as u8;
            out[o + 3] = 255;
        }
    }
    Frame { size: [dw, dh], rgba: out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downscale_keeps_color_and_orientation() {
        // 4×2 BGRX: fila de arriba roja, la de abajo azul.
        let mut src = Vec::new();
        for _ in 0..4 {
            src.extend_from_slice(&[0, 0, 255, 0]);
        }
        for _ in 0..4 {
            src.extend_from_slice(&[255, 0, 0, 0]);
        }
        let f = downscale_bgrx(&src, 4, 2, 16, false, 2);
        assert_eq!(f.size, [2, 1]);
        let f = downscale_bgrx(&src, 4, 2, 16, false, 4);
        assert_eq!(&f.rgba[..4], &[255, 0, 0, 255]);
        assert_eq!(&f.rgba[16..20], &[0, 0, 255, 255]);
        // De abajo arriba: se invierte.
        let f = downscale_bgrx(&src, 4, 2, 16, true, 4);
        assert_eq!(&f.rgba[..4], &[0, 0, 255, 255]);
    }

    #[test]
    fn kinds() {
        assert!(is_video("mkv") && !is_video("txt"));
        assert!(is_text("rs") && !is_text("exe"));
    }
}

#[cfg(test)]
mod manual {
    /// `PREVIEW_VIDEO=ruta cargo test video_real -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn video_real() {
        let Ok(p) = std::env::var("PREVIEW_VIDEO") else { return };
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
            let _ = super::MFStartup(super::MF_VERSION, super::MFSTARTUP_FULL);
        }
        let t = std::time::Instant::now();
        let mut n = 0;
        let mut raw = Vec::new();
        let dur = super::video_frames(std::path::Path::new(&p), 8, 320, &|| true, &mut |k, total, f| {
            let mean: u64 = f.rgba.iter().map(|&b| b as u64).sum::<u64>() / f.rgba.len() as u64;
            println!("fotograma {k}/{total}: {:?} brillo medio {mean} a los {:?}", f.size, t.elapsed());
            if k == 3 {
                raw = f.rgba.clone();
                std::fs::write(std::env::temp_dir().join("fotograma.rgba"), &raw).unwrap();
            }
            n += 1;
        });
        println!("duración {:?} ms, {n} fotogramas en {:?}", dur, t.elapsed());
        let props = super::properties(std::path::Path::new(&p));
        println!("{props:?}");
        assert!(n > 0);
    }
}
