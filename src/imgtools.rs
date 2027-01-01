//! Herramientas de imagen de las acciones contextuales: convertir de formato, redimensionar,
//! comprimir y quitar los metadatos. Siempre escriben un archivo nuevo junto al original (nunca
//! lo sustituyen), así que deshacer es borrar lo creado.
//!
//! Todo bloqueante: llamar desde un hilo de trabajo.

use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, imageops::FilterType};

/// Los formatos a los que se puede convertir (extensión, nombre).
pub const TARGETS: &[(&str, &str)] = &[("png", "PNG"), ("jpg", "JPG"), ("webp", "WebP"), ("bmp", "BMP"), ("tiff", "TIFF"), ("gif", "GIF")];

/// ¿Es una imagen que se puede abrir aquí?
pub fn is_image(p: &Path) -> bool {
    let e = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    matches!(e.as_str(), "png" | "jpg" | "jpeg" | "jfif" | "webp" | "bmp" | "gif" | "tif" | "tiff" | "ico")
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// A otro formato (extensión de `TARGETS`), con calidad para JPG.
    Convert { ext: String, quality: u8 },
    /// Que quepa en `w`×`h` (manteniendo la proporción) o a un porcentaje.
    Resize { w: u32, h: u32, percent: Option<u32> },
    /// Volver a guardar como JPG con menos calidad (y, si se pide, más pequeña).
    Compress { quality: u8, max_side: Option<u32> },
    /// Quitar EXIF, GPS, XMP y comentarios.
    StripMetadata,
}

pub fn open(p: &Path) -> Result<DynamicImage, String> {
    image::ImageReader::open(p).map_err(|e| e.to_string())?.with_guessed_format().map_err(|e| e.to_string())?.decode().map_err(|e| format!("No se pudo leer la imagen: {e}"))
}

fn stem_ext(p: &Path) -> (String, String) {
    (p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default())
}

/// El archivo que resultará de aplicar `op` a `p` (un nombre libre junto a él).
pub fn output_for(p: &Path, op: &Op) -> PathBuf {
    let (stem, ext) = stem_ext(p);
    let name = match op {
        Op::Convert { ext: to, .. } => format!("{stem}.{to}"),
        Op::Resize { w, h, percent } => match percent {
            Some(pc) => format!("{stem} ({pc}%).{ext}"),
            None => format!("{stem} ({w}x{h}).{ext}"),
        },
        Op::Compress { .. } => format!("{stem} (comprimida).jpg"),
        Op::StripMetadata => format!("{stem} (sin metadatos).{ext}"),
    };
    crate::archive::free_name(&p.with_file_name(name))
}

/// Aplica `op` a `p`. Devuelve el archivo creado.
pub fn apply(p: &Path, op: &Op) -> Result<PathBuf, String> {
    let out = output_for(p, op);
    let r = (|| match op {
        Op::StripMetadata => strip(p, &out),
        Op::Convert { ext, quality } => save(&open(p)?, &out, ext, *quality),
        Op::Resize { w, h, percent } => {
            let img = open(p)?;
            let (nw, nh) = match percent {
                Some(pc) => ((img.width() * pc / 100).max(1), (img.height() * pc / 100).max(1)),
                None => fit(img.width(), img.height(), *w, *h),
            };
            let (_, ext) = stem_ext(p);
            save(&img.resize_exact(nw, nh, FilterType::Lanczos3), &out, &ext, 90)
        }
        Op::Compress { quality, max_side } => {
            let mut img = open(p)?;
            if let Some(m) = max_side.filter(|m| img.width().max(img.height()) > *m) {
                img = img.resize(m, m, FilterType::Lanczos3);
            }
            save(&img, &out, "jpg", *quality)
        }
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&out);
    }
    r.map(|_| out)
}

/// Lo más grande que cabe en `w`×`h` con la proporción de la imagen (0 = sin límite).
pub fn fit(iw: u32, ih: u32, w: u32, h: u32) -> (u32, u32) {
    let sw = if w == 0 { f64::INFINITY } else { w as f64 / iw as f64 };
    let sh = if h == 0 { f64::INFINITY } else { h as f64 / ih as f64 };
    let s = sw.min(sh);
    if !s.is_finite() {
        return (iw, ih);
    }
    (((iw as f64 * s).round() as u32).max(1), ((ih as f64 * s).round() as u32).max(1))
}

fn save(img: &DynamicImage, out: &Path, ext: &str, quality: u8) -> Result<(), String> {
    let f = BufWriter::new(std::fs::File::create(out).map_err(|e| e.to_string())?);
    match ext {
        "jpg" | "jpeg" | "jfif" => {
            // JPG no tiene transparencia: lo transparente queda blanco.
            let rgb = flatten(img);
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(f, quality.clamp(1, 100));
            enc.encode_image(&rgb).map_err(|e| e.to_string())
        }
        "webp" => {
            // El codificador de WebP en Rust puro solo guarda sin pérdida.
            let enc = image::codecs::webp::WebPEncoder::new_lossless(f);
            img.to_rgba8().write_with_encoder(enc).map_err(|e| e.to_string())
        }
        "bmp" => flatten(img).write_with_encoder(image::codecs::bmp::BmpEncoder::new(&mut { f })).map_err(|e| e.to_string()),
        other => {
            let fmt = ImageFormat::from_extension(other).ok_or("Formato no soportado")?;
            let mut f = f;
            let img = if fmt == ImageFormat::Gif { DynamicImage::ImageRgba8(img.to_rgba8()) } else { img.clone() };
            img.write_to(&mut std::io::Cursor::new(Vec::new()), fmt).map_err(|e| e.to_string())?;
            let mut buf = std::io::Cursor::new(Vec::new());
            img.write_to(&mut buf, fmt).map_err(|e| e.to_string())?;
            f.write_all(buf.get_ref()).map_err(|e| e.to_string())
        }
    }
}

fn flatten(img: &DynamicImage) -> image::RgbImage {
    let rgba = img.to_rgba8();
    let mut out = image::RgbImage::new(rgba.width(), rgba.height());
    for (o, p) in out.pixels_mut().zip(rgba.pixels()) {
        let a = p[3] as u32;
        let mix = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
        *o = image::Rgb([mix(p[0]), mix(p[1]), mix(p[2])]);
    }
    out
}

/// Quita los metadatos sin volver a comprimir: en JPG se saltan los segmentos APP1…APP15 y los
/// comentarios; en PNG, los bloques de texto y EXIF. Otros formatos se vuelven a guardar.
pub fn strip(p: &Path, out: &Path) -> Result<(), String> {
    let mut data = Vec::new();
    std::fs::File::open(p).and_then(|mut f| f.read_to_end(&mut data)).map_err(|e| e.to_string())?;
    let clean = if data.starts_with(&[0xFF, 0xD8]) {
        strip_jpeg(&data)?
    } else if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        strip_png(&data)?
    } else {
        let (_, ext) = stem_ext(p);
        return save(&open(p)?, out, &ext, 95);
    };
    std::fs::write(out, clean).map_err(|e| e.to_string())
}

fn strip_jpeg(d: &[u8]) -> Result<Vec<u8>, String> {
    let bad = || "JPG dañado".to_string();
    let mut out = vec![0xFF, 0xD8];
    let mut i = 2;
    while i + 4 <= d.len() {
        if d[i] != 0xFF {
            return Err(bad());
        }
        let m = d[i + 1];
        // Desde el inicio de los datos de la imagen, todo tal cual.
        if m == 0xDA {
            out.extend_from_slice(&d[i..]);
            return Ok(out);
        }
        let len = u16::from_be_bytes([d[i + 2], d[i + 3]]) as usize;
        let end = i + 2 + len;
        if end > d.len() {
            return Err(bad());
        }
        // APP1…APP15 (EXIF, XMP, Photoshop/IPTC…) y COM fuera; APP0 (JFIF) se queda. APP2 con
        // el perfil de color ICC también, para que los colores no cambien.
        let icc = m == 0xE2 && d[i + 4..end].starts_with(b"ICC_PROFILE");
        let drop = (0xE1..=0xEF).contains(&m) && !icc || m == 0xFE;
        if !drop {
            out.extend_from_slice(&d[i..end]);
        }
        i = end;
    }
    Err(bad())
}

fn strip_png(d: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = d[..8].to_vec();
    let mut i = 8;
    while i + 12 <= d.len() {
        let len = u32::from_be_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]) as usize;
        let kind = &d[i + 4..i + 8];
        let end = i + 12 + len;
        if end > d.len() {
            return Err("PNG dañado".into());
        }
        if !matches!(kind, b"tEXt" | b"iTXt" | b"zTXt" | b"eXIf" | b"tIME") {
            out.extend_from_slice(&d[i..end]);
        }
        i = end;
        if kind == b"IEND" {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_resize_compress_strip() {
        let d = std::env::temp_dir().join(format!("exr-imagen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let src = d.join("foto.png");
        let mut img = image::RgbaImage::new(400, 200);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgba([(x % 256) as u8, (y % 256) as u8, 128, if x < 20 { 0 } else { 255 }]);
        }
        img.save(&src).unwrap();
        for (ext, _) in TARGETS {
            let out = apply(&src, &Op::Convert { ext: ext.to_string(), quality: 85 }).unwrap();
            assert_eq!(out.extension().unwrap().to_string_lossy(), *ext);
            let back = open(&out).unwrap();
            assert_eq!((back.width(), back.height()), (400, 200), "{ext}");
        }
        let r = apply(&src, &Op::Resize { w: 100, h: 100, percent: None }).unwrap();
        assert_eq!(r.file_name().unwrap().to_string_lossy(), "foto (100x100).png");
        let i = open(&r).unwrap();
        assert_eq!((i.width(), i.height()), (100, 50));
        let r = apply(&src, &Op::Resize { w: 0, h: 0, percent: Some(50) }).unwrap();
        assert_eq!((open(&r).unwrap().width()), 200);
        let c = apply(&d.join("foto.jpg"), &Op::Compress { quality: 40, max_side: Some(120) }).unwrap();
        let ci = open(&c).unwrap();
        assert_eq!(ci.width().max(ci.height()), 120);
        // Metadatos: un JPG con un APP1 «Exif» y un comentario; tras quitarlos, la imagen es igual.
        let jpg = std::fs::read(d.join("foto.jpg")).unwrap();
        let mut with = vec![0xFF, 0xD8];
        let exif = b"Exif\0\0GPS secreto";
        with.extend_from_slice(&[0xFF, 0xE1]);
        with.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
        with.extend_from_slice(exif);
        with.extend_from_slice(&[0xFF, 0xFE, 0x00, 0x08]);
        with.extend_from_slice(b"hola!!");
        with.extend_from_slice(&jpg[2..]);
        let m = d.join("meta.jpg");
        std::fs::write(&m, &with).unwrap();
        let s = apply(&m, &Op::StripMetadata).unwrap();
        let bytes = std::fs::read(&s).unwrap();
        assert!(!bytes.windows(7).any(|w| w == b"secreto") && !bytes.windows(4).any(|w| w == b"hola"));
        assert_eq!(bytes.len(), jpg.len());
        assert_eq!(open(&s).unwrap().width(), 400);
        let _ = std::fs::remove_dir_all(&d);
    }
}
