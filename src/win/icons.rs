//! Iconos, miniaturas y nombres de tipo del shell, convertidos a píxeles RGBA.
//! Dos hilos COM propios los resuelven (uno para iconos, otro para miniaturas, que pueden tardar
//! mucho más): la interfaz nunca espera por una imagen.
//! Caché por extensión (todos los .txt comparten icono); por ruta solo donde cada archivo
//! tiene el suyo (.exe, .ico, .lnk, .url, unidades) y en las miniaturas.

use std::path::{Path, PathBuf};

use crossbeam_channel::{Receiver, Sender, unbounded};
use windows::Win32::{
    Foundation::SIZE,
    Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
        DeleteObject, GetDIBits, GetObjectW, HBITMAP, HGDIOBJ,
    },
    Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_FLAGS_AND_ATTRIBUTES},
    System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx},
    UI::{
        Shell::{
            IShellItemImageFactory, SHCreateItemFromParsingName, SHFILEINFOW, SHGFI_FLAGS, SHGFI_ICON,
            SHGFI_SMALLICON, SHGFI_TYPENAME, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW, SIIGBF,
            SIIGBF_ICONONLY, SIIGBF_RESIZETOFIT, SIIGBF_THUMBNAILONLY,
        },
        WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO},
    },
};
use windows::core::PCWSTR;

use super::wide::{from_wide, wide};

/// Lado en píxeles de los iconos grandes y miniaturas (se dibujan a 64 puntos; así quedan
/// nítidos también con la pantalla al 150 % o 200 %).
pub const LARGE_PX: i32 = 128;
/// Iconos grandes de tipos y carpetas (no miniaturas).
pub const ICON_PX: i32 = 256;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum IconKey {
    /// Cualquier carpeta corriente.
    Folder,
    /// Archivos con esta extensión (minúsculas, sin punto; vacía = sin extensión).
    Ext(String),
    /// Un elemento con icono propio (programa, acceso directo, unidad, carpeta especial).
    Path(PathBuf),
    /// La miniatura de un archivo (fotos, vídeos, PDF…).
    Thumb(PathBuf),
    /// La insignia de estilo Material de una extensión (esquina del icono en la vista de iconos).
    Badge(String),
    /// Una carpeta personalizada por el usuario (color, insignia o imagen; ver `identity`).
    Styled(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IconSize {
    Small,
    Large,
}

impl IconKey {
    pub fn for_entry(dir: &Path, name: &str, is_dir: bool, ext: &str) -> IconKey {
        if is_dir {
            match crate::identity::spec(&dir.join(name)) {
                Some(s) => IconKey::Styled(s),
                None => IconKey::Folder,
            }
        } else if matches!(ext, "exe" | "ico" | "lnk" | "url" | "scr" | "cpl" | "msc") {
            IconKey::Path(dir.join(name))
        } else {
            IconKey::Ext(ext.to_string())
        }
    }
}

/// Extensiones con miniatura que merece la pena pedir en la vista de iconos.
pub fn has_thumbnail(ext: &str) -> bool {
    matches!(
        ext,
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "heif" | "avif" | "tif" | "tiff" | "jxl"
            | "ico" | "svg" | "psd" | "raw" | "cr2" | "nef" | "arw" | "dng"
            | "mp4" | "mkv" | "mov" | "avi" | "wmv" | "webm" | "m4v" | "mpg" | "mpeg"
            | "pdf" | "docx" | "xlsx" | "pptx"
            | "stl" | "obj" | "glb" | "gltf" | "fbx" | "3mf"
    )
}

pub struct IconReq {
    pub key: IconKey,
    pub size: IconSize,
    /// Un archivo real del tipo (para pedir al shell el icono grande de una extensión).
    pub sample: Option<PathBuf>,
}

pub struct IconData {
    pub key: IconKey,
    pub icon_size: IconSize,
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
    pub premultiplied: bool,
    pub type_name: String,
}

pub struct IconWorker {
    tx: Sender<IconReq>,
    thumb_tx: Sender<IconReq>,
    pub rx: Receiver<IconData>,
}

impl IconWorker {
    pub fn start(repaint: impl Fn() + Send + Sync + 'static) -> Self {
        let repaint = std::sync::Arc::new(repaint);
        let (tx, req_rx) = unbounded::<IconReq>();
        let (thumb_tx, thumb_rx) = unbounded::<IconReq>();
        let (res_tx, rx) = unbounded::<IconData>();
        {
            let res_tx = res_tx.clone();
            let repaint = repaint.clone();
            std::thread::Builder::new()
                .name("iconos".into())
                .spawn(move || {
                    com_init();
                    while let Ok(req) = req_rx.recv() {
                        // Agrupa las peticiones que ya esperan para repintar una sola vez.
                        let mut batch = vec![req];
                        batch.extend(req_rx.try_iter());
                        for req in batch {
                            if let Some(d) = resolve(req) {
                                let _ = res_tx.send(d);
                            }
                        }
                        repaint();
                    }
                })
                .expect("hilo de iconos");
        }
        std::thread::Builder::new()
            .name("miniaturas".into())
            .spawn(move || {
                com_init();
                crate::win::shell::below_normal_thread();
                let mut queue: Vec<IconReq> = Vec::new();
                loop {
                    if queue.is_empty() {
                        match thumb_rx.recv() {
                            Ok(r) => queue.push(r),
                            Err(_) => return,
                        }
                    }
                    queue.extend(thumb_rx.try_iter());
                    // Lo último pedido es lo que se ve ahora: primero eso. Al bajar rápido por
                    // una carpeta de fotos, lo que ya pasó de largo se descarta.
                    if queue.len() > 300 {
                        queue.drain(..queue.len() - 300);
                    }
                    let Some(req) = queue.pop() else { continue };
                    if let Some(d) = resolve(req) {
                        let _ = res_tx.send(d);
                        repaint();
                    }
                }
            })
            .expect("hilo de miniaturas");
        Self { tx, thumb_tx, rx }
    }

    pub fn request(&self, req: IconReq) {
        if matches!(req.key, IconKey::Thumb(_)) {
            let _ = self.thumb_tx.send(req);
        } else {
            let _ = self.tx.send(req);
        }
    }
}

fn com_init() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    }
}

fn resolve(req: IconReq) -> Option<IconData> {
    if req.size == IconSize::Large {
        return resolve_large(req);
    }
    let key = req.key;
    let (path, attrs, flags): (String, FILE_FLAGS_AND_ATTRIBUTES, SHGFI_FLAGS) = match &key {
        IconKey::Folder | IconKey::Styled(_) => ("carpeta".into(), FILE_ATTRIBUTE_DIRECTORY, SHGFI_USEFILEATTRIBUTES),
        IconKey::Ext(e) => (format!("archivo.{e}"), FILE_ATTRIBUTE_NORMAL, SHGFI_USEFILEATTRIBUTES),
        IconKey::Path(p) | IconKey::Thumb(p) => (p.display().to_string(), FILE_ATTRIBUTE_NORMAL, SHGFI_FLAGS(0)),
        IconKey::Badge(_) => return None,
    };
    let w = wide(&path);
    let mut info = SHFILEINFOW::default();
    let ok = unsafe {
        SHGetFileInfoW(
            PCWSTR(w.as_ptr()),
            attrs,
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags | SHGFI_ICON | SHGFI_SMALLICON | SHGFI_TYPENAME,
        )
    };
    let material = match &key {
        IconKey::Ext(e) => super::material::svg_for(e),
        _ => None,
    };
    if let IconKey::Styled(spec) = &key {
        let type_name = if ok != 0 { from_wide(&info.szTypeName) } else { String::new() };
        if !info.hIcon.is_invalid() {
            unsafe {
                let _ = DestroyIcon(info.hIcon);
            }
        }
        let (size, rgba) = crate::identity::render(spec, 32)?;
        return Some(IconData { key, icon_size: IconSize::Small, size, rgba, premultiplied: true, type_name });
    }
    if let Some(svg) = material {
        // Icono al estilo Material: el dibujo es nuestro; el nombre del tipo, el de Windows.
        let type_name = if ok != 0 { from_wide(&info.szTypeName) } else { String::new() };
        if !info.hIcon.is_invalid() {
            unsafe {
                let _ = DestroyIcon(info.hIcon);
            }
        }
        let (size, rgba) = super::material::rasterize(svg, 32, 1.0)?;
        return Some(IconData { key, icon_size: IconSize::Small, size, rgba, premultiplied: true, type_name });
    }
    if ok == 0 || info.hIcon.is_invalid() {
        return None;
    }
    let type_name = from_wide(&info.szTypeName);
    let px = unsafe { icon_rgba(info.hIcon) };
    unsafe {
        let _ = DestroyIcon(info.hIcon);
    }
    let (size, rgba) = px?;
    Some(IconData { key, icon_size: IconSize::Small, size, rgba, premultiplied: false, type_name })
}

/// Iconos grandes y miniaturas con `IShellItemImageFactory`, que escala bien cada icono y
/// genera la miniatura con los mismos complementos que usa el Explorador.
fn resolve_large(req: IconReq) -> Option<IconData> {
    if let IconKey::Badge(e) = &req.key {
        let (size, rgba) = super::material::rasterize(super::material::svg_for(e)?, 96, 1.0)?;
        return Some(IconData { key: req.key, icon_size: IconSize::Large, size, rgba, premultiplied: true, type_name: String::new() });
    }
    if let IconKey::Styled(spec) = &req.key {
        let (size, rgba) = crate::identity::render(spec, ICON_PX as u32)?;
        return Some(IconData { key: req.key, icon_size: IconSize::Large, size, rgba, premultiplied: true, type_name: String::new() });
    }
    // Modelos 3D: la miniatura que traiga el 3MF o el modelo dibujado.
    if let IconKey::Thumb(p) = &req.key
        && !crate::archive::is_inside(p)
        && let Some(ext) = p.extension().map(|e| e.to_string_lossy().to_lowercase())
        && super::model3d::is_model(&ext)
    {
        if ext == "3mf"
            && let Some(png) = super::model3d_fmt::thumbnail_3mf(p)
            && let Some(d) = png_thumb(&png, &req.key)
        {
            return Some(d);
        }
        if let Some(tris) = super::model3d::load(p) {
            let f = super::model3d::render(&tris, 0.6, LARGE_PX as usize);
            return Some(IconData { key: req.key, icon_size: IconSize::Large, size: f.size, rgba: f.rgba, premultiplied: false, type_name: String::new() });
        }
    }
    let (path, flags): (PathBuf, SIIGBF) = match &req.key {
        IconKey::Folder => (std::env::temp_dir(), SIIGBF_ICONONLY),
        IconKey::Ext(e) => match req.sample.clone() {
            Some(p) if p.exists() => (p, SIIGBF_ICONONLY),
            // Sin un archivo real del tipo (p. ej. dentro de un comprimido): uno vacío de muestra.
            _ => (sample_file(e)?, SIIGBF_ICONONLY),
        },
        IconKey::Path(p) => (p.clone(), SIIGBF_ICONONLY),
        // Miniaturas de lo que hay dentro de un comprimido: se extrae a un temporal (si no es enorme).
        IconKey::Thumb(p) if crate::archive::is_inside(p) => {
            if !crate::archive::random_access(p) {
                return None;
            }
            (crate::archive::materialize(p, 64 << 20).ok()?, SIIGBF_THUMBNAILONLY)
        }
        IconKey::Thumb(p) => (p.clone(), SIIGBF_THUMBNAILONLY),
        IconKey::Badge(_) | IconKey::Styled(_) => return None,
    };
    let w = wide(&path);
    let bmp = unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None).ok()?;
        // Los iconos (pocos y guardados en caché) a 256 para que los "muy grandes" salgan nítidos;
        // las miniaturas, que son muchas, a 128.
        let px = if matches!(req.key, IconKey::Thumb(_)) { LARGE_PX } else { ICON_PX };
        f.GetImage(SIZE { cx: px, cy: px }, flags | SIIGBF_RESIZETOFIT).ok()?
    };
    let px = unsafe { bitmap_rgba(bmp) };
    unsafe {
        let _ = DeleteObject(HGDIOBJ(bmp.0));
    }
    let (size, rgba, premultiplied) = px?;
    Some(IconData { key: req.key, icon_size: IconSize::Large, size, rgba, premultiplied, type_name: String::new() })
}

/// Una imagen PNG en memoria → miniatura (se deja en un temporal y la lee el propio Windows).
fn png_thumb(png: &[u8], key: &IconKey) -> Option<IconData> {
    let dir = std::env::temp_dir().join("Lince").join("miniaturas");
    std::fs::create_dir_all(&dir).ok()?;
    let h = xxhash_rust::xxh3::xxh3_64(png);
    let p = dir.join(format!("{h:016x}.png"));
    if !p.exists() {
        std::fs::write(&p, png).ok()?;
    }
    let w = wide(&p);
    let bmp = unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None).ok()?;
        f.GetImage(SIZE { cx: LARGE_PX, cy: LARGE_PX }, SIIGBF_THUMBNAILONLY | SIIGBF_RESIZETOFIT).ok()?
    };
    let px = unsafe { bitmap_rgba(bmp) };
    unsafe {
        let _ = DeleteObject(HGDIOBJ(bmp.0));
    }
    let (size, rgba, premultiplied) = px?;
    Some(IconData { key: key.clone(), icon_size: IconSize::Large, size, rgba, premultiplied, type_name: String::new() })
}

/// Un archivo vacío con esta extensión, para pedir al shell su icono grande.
fn sample_file(ext: &str) -> Option<PathBuf> {
    if ext.is_empty() || ext.contains(['\\', '/', ':']) {
        return None;
    }
    let dir = std::env::temp_dir().join("Lince").join("muestras");
    let p = dir.join(format!("muestra.{ext}"));
    if !p.exists() {
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::write(&p, b"").ok()?;
    }
    Some(p)
}

/// HBITMAP de 32 bits → RGBA de arriba abajo. Devuelve si el alfa viene premultiplicado.
pub(crate) unsafe fn bitmap_rgba(bmp: HBITMAP) -> Option<([usize; 2], Vec<u8>, bool)> {
    unsafe {
        let mut bm = BITMAP::default();
        if GetObjectW(HGDIOBJ(bmp.0), std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _)) == 0 {
            return None;
        }
        let (w, h) = (bm.bmWidth as usize, bm.bmHeight.unsigned_abs() as usize);
        if w == 0 || h == 0 {
            return None;
        }
        let mut px = read_bits(bmp, w, h)?;
        // Fotos sin canal alfa: opacas. Iconos con alfa: vienen premultiplicados.
        let has_alpha = px.chunks_exact(4).any(|p| p[3] != 0);
        for p in px.chunks_exact_mut(4) {
            p.swap(0, 2);
            if !has_alpha {
                p[3] = 255;
            }
        }
        Some(([w, h], px, has_alpha))
    }
}

unsafe fn read_bits(bmp: HBITMAP, w: usize, h: usize) -> Option<Vec<u8>> {
    unsafe {
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32), // de arriba abajo
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u8; w * h * 4];
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut bmi, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        (lines != 0).then_some(px)
    }
}

/// HICON → RGBA (de arriba abajo).
unsafe fn icon_rgba(icon: HICON) -> Option<([usize; 2], Vec<u8>)> {
    unsafe {
        let mut ii = ICONINFO::default();
        GetIconInfo(icon, &mut ii).ok()?;
        let result = (|| {
            let mut bm = BITMAP::default();
            if GetObjectW(HGDIOBJ(ii.hbmColor.0), std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _)) == 0 {
                return None;
            }
            let (w, h) = (bm.bmWidth as usize, bm.bmHeight as usize);
            let mut px = read_bits(ii.hbmColor, w, h)?;
            // BGRA → RGBA. Iconos antiguos sin canal alfa: opacos.
            let has_alpha = px.chunks_exact(4).any(|p| p[3] != 0);
            for p in px.chunks_exact_mut(4) {
                p.swap(0, 2);
                if !has_alpha {
                    p[3] = 255;
                }
            }
            Some(([w, h], px))
        })();
        let _ = DeleteObject(HGDIOBJ(ii.hbmColor.0));
        let _ = DeleteObject(HGDIOBJ(ii.hbmMask.0));
        result
    }
}

// --- Caché en disco de los iconos pequeños ---
//
// Pedir al shell el icono y el nombre de tipo de cada extensión tarda: sin caché, la lista sale
// primero sin iconos y con «Archivo MD» y un momento después cambia. Se guardan al cerrar y se
// cargan al abrir; el shell se consulta igual y, si algo cambió (otro programa predeterminado),
// lo nuevo sustituye a lo guardado.

const CACHE_MAGIC: &[u8; 6] = b"EXIC02";
const CACHE_MAX: usize = 600;

fn cache_file() -> PathBuf {
    crate::settings::cache_dir().join("iconos.bin")
}

/// ¿Se guarda este icono? Los pequeños de carpetas, extensiones y elementos con icono propio; los
/// grandes solo de carpetas y extensiones (el del panel de la derecha).
pub fn cacheable(d: &IconData) -> bool {
    let kind_ok = match d.icon_size {
        IconSize::Small => !matches!(d.key, IconKey::Thumb(_) | IconKey::Styled(_)),
        IconSize::Large => matches!(d.key, IconKey::Folder | IconKey::Ext(_)),
    };
    // Los de estilo Material no: se dibujan al momento y dependen del tema y del ajuste.
    let material = d.icon_size == IconSize::Small && matches!(&d.key, IconKey::Ext(e) if super::material::active_for(e));
    kind_ok && !material && d.rgba.len() == d.size[0] * d.size[1] * 4
}
const CACHE_MAX_LARGE: usize = 48;

pub fn load_cache() -> Vec<IconData> {
    load_cache_from(&cache_file()).unwrap_or_default()
}

fn load_cache_from(f: &Path) -> Option<Vec<IconData>> {
    let b = std::fs::read(f).ok()?;
    let mut r = b.strip_prefix(CACHE_MAGIC.as_slice())?;
    fn take<'a>(r: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        if r.len() < n {
            return None;
        }
        let (a, b) = r.split_at(n);
        *r = b;
        Some(a)
    }
    fn u16_(r: &mut &[u8]) -> Option<usize> {
        Some(u16::from_le_bytes(take(r, 2)?.try_into().ok()?) as usize)
    }
    fn text(r: &mut &[u8]) -> Option<String> {
        let n = u16_(r)?;
        String::from_utf8(take(r, n)?.to_vec()).ok()
    }
    let n = u16_(&mut r)?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let kind = take(&mut r, 1)?[0];
        let icon_size = if kind & 0x80 != 0 { IconSize::Large } else { IconSize::Small };
        let k = text(&mut r)?;
        let key = match kind & 0x7f {
            0 => IconKey::Folder,
            1 => IconKey::Ext(k),
            2 => IconKey::Path(PathBuf::from(k)),
            _ => return None,
        };
        let (w, h) = (u16_(&mut r)?, u16_(&mut r)?);
        let premultiplied = take(&mut r, 1)?[0] != 0;
        let type_name = text(&mut r)?;
        let rgba = take(&mut r, w * h * 4)?.to_vec();
        if icon_size == IconSize::Small && matches!(&key, IconKey::Ext(e) if super::material::active_for(e)) {
            continue;
        }
        out.push(IconData { key, icon_size, size: [w, h], rgba, premultiplied, type_name });
    }
    Some(out)
}

pub fn save_cache<'a>(items: impl Iterator<Item = &'a IconData>) {
    let _ = save_cache_to(&cache_file(), items);
}

fn save_cache_to<'a>(f: &Path, items: impl Iterator<Item = &'a IconData>) -> std::io::Result<()> {
    let mut large = 0;
    let items: Vec<&IconData> = items
        .filter(|d| cacheable(d) && d.size[0] <= 256 && d.size[1] <= 256)
        .filter(|d| {
            large += (d.icon_size == IconSize::Large) as usize;
            d.icon_size == IconSize::Small || large <= CACHE_MAX_LARGE
        })
        .take(CACHE_MAX)
        .collect();
    let mut b = CACHE_MAGIC.to_vec();
    let text = |b: &mut Vec<u8>, s: &str| {
        let s = &s.as_bytes()[..s.len().min(u16::MAX as usize)];
        b.extend_from_slice(&(s.len() as u16).to_le_bytes());
        b.extend_from_slice(s);
    };
    b.extend_from_slice(&(items.len() as u16).to_le_bytes());
    for d in items {
        let (kind, k) = match &d.key {
            IconKey::Folder => (0u8, String::new()),
            IconKey::Ext(e) => (1, e.clone()),
            IconKey::Path(p) => (2, p.to_string_lossy().into_owned()),
            IconKey::Thumb(_) | IconKey::Badge(_) | IconKey::Styled(_) => continue,
        };
        b.push(kind | if d.icon_size == IconSize::Large { 0x80 } else { 0 });
        text(&mut b, &k);
        b.extend_from_slice(&(d.size[0] as u16).to_le_bytes());
        b.extend_from_slice(&(d.size[1] as u16).to_le_bytes());
        b.push(d.premultiplied as u8);
        text(&mut b, &d.type_name);
        b.extend_from_slice(&d.rgba);
    }
    if let Some(dir) = f.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, &b)?;
    std::fs::rename(&tmp, f)
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    #[test]
    fn la_cache_de_iconos_vuelve_igual() {
        let dir = std::env::temp_dir().join(format!("explorador-iconos-{}", std::process::id()));
        let f = dir.join("iconos.bin");
        let a = IconData { key: IconKey::Ext("zzq".into()), icon_size: IconSize::Small, size: [2, 1], rgba: vec![1, 2, 3, 4, 5, 6, 7, 8], premultiplied: false, type_name: "Archivo ZZQ".into() };
        let b = IconData { key: IconKey::Folder, icon_size: IconSize::Large, size: [1, 1], rgba: vec![9, 9, 9, 9], premultiplied: true, type_name: String::new() };
        let thumb = IconData { key: IconKey::Thumb(PathBuf::from("x.jpg")), icon_size: IconSize::Small, size: [1, 1], rgba: vec![0; 4], premultiplied: false, type_name: String::new() };
        save_cache_to(&f, [&a, &b, &thumb].into_iter()).unwrap();
        let back = load_cache_from(&f).unwrap();
        assert_eq!(back.len(), 2);
        assert_eq!((&back[0].key, back[0].size, &back[0].rgba, &back[0].type_name), (&a.key, a.size, &a.rgba, &a.type_name));
        assert_eq!((&back[1].key, back[1].icon_size, back[1].premultiplied), (&b.key, IconSize::Large, true));
        // Un archivo cortado no se lee a medias.
        let bytes = std::fs::read(&f).unwrap();
        std::fs::write(&f, &bytes[..bytes.len() - 3]).unwrap();
        assert!(load_cache_from(&f).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}

