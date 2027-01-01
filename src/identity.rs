//! Identidad de carpetas: color, insignia, icono propio y fondo para cada carpeta, guardados por
//! Lince (no en `desktop.ini`), así que funcionan en cualquier unidad y no dependen de Windows.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

/// Colores para las carpetas (los mismos tonos que las etiquetas, más algunos).
pub const COLORS: &[(&str, [u8; 3])] = &[
    ("Rojo", [255, 95, 87]),
    ("Naranja", [255, 159, 10]),
    ("Amarillo", [255, 204, 0]),
    ("Verde", [52, 199, 89]),
    ("Menta", [0, 199, 190]),
    ("Azul", [10, 132, 255]),
    ("Índigo", [94, 92, 230]),
    ("Morado", [191, 90, 242]),
    ("Rosa", [255, 55, 95]),
    ("Marrón", [172, 142, 104]),
    ("Gris", [142, 142, 147]),
    ("Grafito", [72, 72, 74]),
];

/// Insignias que se ofrecen (iconos de Material Icon Theme, por nombre).
pub const BADGES: &[(&str, &str)] = &[
    ("image", "Imágenes"),
    ("video", "Vídeo"),
    ("audio", "Música"),
    ("document", "Documentos"),
    ("pdf", "PDF"),
    ("table", "Tablas"),
    ("powerpoint", "Presentaciones"),
    ("font", "Fuentes"),
    ("zip", "Comprimidos"),
    ("database", "Datos"),
    ("git", "Git"),
    ("console", "Terminal"),
    ("settings", "Ajustes"),
    ("key", "Claves"),
    ("lock", "Privado"),
    ("email", "Correo"),
    ("todo", "Pendiente"),
    ("log", "Registros"),
    ("blender", "Blender"),
    ("3d", "3D"),
    ("figma", "Diseño"),
    ("adobe-photoshop", "Photoshop"),
    ("unity", "Unity"),
    ("godot", "Godot"),
    ("rust", "Rust"),
    ("python", "Python"),
    ("javascript", "JavaScript"),
    ("typescript", "TypeScript"),
    ("react", "React"),
    ("html", "Web"),
    ("docker", "Docker"),
    ("android", "Android"),
    ("minecraft", "Minecraft"),
    ("chess", "Juegos"),
    ("certificate", "Certificados"),
    ("search", "Buscar"),
];

/// El color de carpeta si solo se pone una insignia (el amarillo de las carpetas de Windows).
pub const DEFAULT_FOLDER: [u8; 3] = [250, 196, 66];

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Style {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    /// Una imagen propia como icono (PNG, JPG, ICO, SVG…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg_color: Option<[u8; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg_image: Option<PathBuf>,
}

impl Style {
    pub fn is_empty(&self) -> bool {
        *self == Style::default()
    }

    /// Lo que cambia el icono, como texto (sirve de clave para la caché de iconos).
    pub fn spec(&self) -> Option<String> {
        if self.color.is_none() && self.badge.is_none() && self.icon.is_none() {
            return None;
        }
        let mut s = String::new();
        if let Some([r, g, b]) = self.color {
            s += &format!("c={r:02x}{g:02x}{b:02x}|");
        }
        if let Some(b) = &self.badge {
            s += &format!("b={b}|");
        }
        if let Some(i) = &self.icon {
            s += &format!("i={}|", i.display());
        }
        Some(s)
    }

    pub fn has_background(&self) -> bool {
        self.bg_color.is_some() || self.bg_image.is_some()
    }
}

type Map = HashMap<String, (PathBuf, Style)>;

static STORE: RwLock<Option<Map>> = RwLock::new(None);
/// Sin ninguna carpeta personalizada (lo normal): ni se mira el mapa.
static ANY: AtomicBool = AtomicBool::new(false);
static TESTING: AtomicBool = AtomicBool::new(false);

fn key(p: &Path) -> String {
    p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

fn file() -> PathBuf {
    crate::settings::config_dir().join("carpetas.json")
}

/// Se llama al empezar.
pub fn load() {
    let map: Map = std::fs::read_to_string(file())
        .ok()
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    ANY.store(!map.is_empty(), Ordering::Relaxed);
    *STORE.write().unwrap() = Some(map);
}

fn save(map: &Map) {
    ANY.store(!map.is_empty(), Ordering::Relaxed);
    if TESTING.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(s) = serde_json::to_string_pretty(map) {
        let f = file();
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = f.with_extension("json.tmp");
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, &f);
        }
    }
}

pub fn get(p: &Path) -> Option<Style> {
    if !ANY.load(Ordering::Relaxed) {
        return None;
    }
    STORE.read().ok()?.as_ref()?.get(&key(p)).map(|(_, s)| s.clone())
}

/// La clave de icono de una carpeta personalizada (llamada para cada carpeta que se dibuja).
pub fn spec(p: &Path) -> Option<String> {
    if !ANY.load(Ordering::Relaxed) {
        return None;
    }
    STORE.read().ok()?.as_ref()?.get(&key(p)).and_then(|(_, s)| s.spec())
}

pub fn set(p: &Path, style: Style) {
    let mut g = STORE.write().unwrap();
    let map = g.get_or_insert_with(Map::new);
    if style.is_empty() {
        map.remove(&key(p));
    } else {
        map.insert(key(p), (p.to_path_buf(), style));
    }
    save(map);
}

/// Tras cambiar el nombre o mover: la carpeta (y lo personalizado de dentro) conserva su estilo.
pub fn renamed(old: &Path, new: &Path) {
    if !ANY.load(Ordering::Relaxed) {
        return;
    }
    let mut g = STORE.write().unwrap();
    let Some(map) = g.as_mut() else { return };
    let (ko, kn) = (key(old), key(new));
    let moved: Vec<String> = map.keys().filter(|k| **k == ko || k.starts_with(&format!("{ko}\\"))).cloned().collect();
    if moved.is_empty() {
        return;
    }
    for k in moved {
        if let Some((p, s)) = map.remove(&k) {
            let rest = p.strip_prefix(old).map(Path::to_path_buf).unwrap_or_default();
            let np = if rest.as_os_str().is_empty() { new.to_path_buf() } else { new.join(rest) };
            map.insert(format!("{kn}{}", &k[ko.len()..]), (np, s));
        }
    }
    save(map);
}

// ───────────────────────────── Dibujo del icono ─────────────────────────────

fn folder_svg([r, g, b]: [u8; 3]) -> String {
    let dark = |c: u8| (c as f32 * 0.78) as u8;
    let light = |c: u8| (c as f32 + (255.0 - c as f32) * 0.22) as u8;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
<defs><linearGradient id="f" x1="0" y1="0" x2="0" y2="1">
<stop offset="0" stop-color="#{:02x}{:02x}{:02x}"/><stop offset="1" stop-color="#{r:02x}{g:02x}{b:02x}"/></linearGradient></defs>
<path d="M5 14.5A4.5 4.5 0 0 1 9.5 10h13.6a3 3 0 0 1 2.1.9l3.6 3.6h25.7A4.5 4.5 0 0 1 59 19v30a4.5 4.5 0 0 1-4.5 4.5h-45A4.5 4.5 0 0 1 5 49z" fill="#{:02x}{:02x}{:02x}"/>
<path d="M5 23.5A4.5 4.5 0 0 1 9.5 19h45a4.5 4.5 0 0 1 4.5 4.5V50a4.5 4.5 0 0 1-4.5 4.5h-45A4.5 4.5 0 0 1 5 50z" fill="url(#f)"/>
<path d="M9.5 19.6h45" stroke="#ffffff" stroke-opacity=".45" stroke-width="1.2" stroke-linecap="round"/>
</svg>"##,
        light(r),
        light(g),
        light(b),
        dark(r),
        dark(g),
        dark(b),
    )
}

/// Los campos de una clave de icono (`c=…|b=…|i=…|`).
fn parse(spec: &str) -> Style {
    let mut s = Style::default();
    for part in spec.split('|') {
        let Some((k, v)) = part.split_once('=') else { continue };
        match k {
            "c" if v.len() == 6 => {
                let h = |i: usize| u8::from_str_radix(&v[i..i + 2], 16).unwrap_or(0);
                s.color = Some([h(0), h(2), h(4)]);
            }
            "b" => s.badge = Some(v.to_string()),
            "i" => s.icon = Some(PathBuf::from(v)),
            _ => {}
        }
    }
    s
}

fn svg_pixmap(svg: &[u8], px: u32) -> Option<resvg::tiny_skia::Pixmap> {
    let (_, rgba) = crate::win::material::rasterize(svg, px, 1.0)?;
    resvg::tiny_skia::Pixmap::from_vec(rgba, resvg::tiny_skia::IntSize::from_wh(px, px)?)
}

/// Una imagen cualquiera → pixmap (premultiplicado) que cabe en `px`×`px`.
fn image_pixmap(p: &Path, px: u32) -> Option<resvg::tiny_skia::Pixmap> {
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ext == "svg" {
        return svg_pixmap(&std::fs::read(p).ok()?, px);
    }
    let img = image::open(p).ok()?.thumbnail(px, px).to_rgba8();
    let (w, h) = img.dimensions();
    let mut data = img.into_raw();
    for c in data.chunks_exact_mut(4) {
        let a = c[3] as u32;
        for v in &mut c[..3] {
            *v = ((*v as u32 * a + 127) / 255) as u8;
        }
    }
    resvg::tiny_skia::Pixmap::from_vec(data, resvg::tiny_skia::IntSize::from_wh(w, h)?)
}

/// El icono de una carpeta personalizada, `px`×`px`, en RGBA premultiplicado.
pub fn render(spec: &str, px: u32) -> Option<([usize; 2], Vec<u8>)> {
    use resvg::tiny_skia::{Pixmap, PixmapPaint, Transform};
    let st = parse(spec);
    let mut canvas = Pixmap::new(px, px)?;
    let paint = PixmapPaint { quality: resvg::tiny_skia::FilterQuality::Bicubic, ..Default::default() };
    let custom = st.icon.as_deref().and_then(|p| image_pixmap(p, px));
    let has_custom = custom.is_some();
    match custom {
        Some(img) => {
            // La imagen, centrada, con un pequeño margen (como los iconos de Windows).
            let side = px as f32 * 0.9;
            let k = side / img.width().max(img.height()) as f32;
            let (dx, dy) = ((px as f32 - img.width() as f32 * k) / 2.0, (px as f32 - img.height() as f32 * k) / 2.0);
            canvas.draw_pixmap(0, 0, img.as_ref(), &paint, Transform::from_row(k, 0.0, 0.0, k, dx, dy), None);
        }
        None => {
            let folder = svg_pixmap(folder_svg(st.color.unwrap_or(DEFAULT_FOLDER)).as_bytes(), px)?;
            canvas.draw_pixmap(0, 0, folder.as_ref(), &paint, Transform::identity(), None);
        }
    }
    if let Some(svg) = st.badge.as_deref().and_then(crate::win::material::svg_named) {
        let f = px as f32;
        // Sobre una imagen propia, en la esquina; sobre la carpeta, en el centro del frente (como
        // en macOS). Siempre sobre un disco blanco, para que se lea sobre cualquier color.
        let (d, cx, cy) = if has_custom { (f * 0.42, f * 0.77, f * 0.77) } else { (f * 0.44, f * 0.5, f * 37.5 / 64.0) };
        let mut pb = resvg::tiny_skia::PathBuilder::new();
        pb.push_circle(cx, cy, d / 2.0);
        if let Some(path) = pb.finish() {
            let mut p = resvg::tiny_skia::Paint::default();
            p.set_color_rgba8(255, 255, 255, 235);
            p.anti_alias = true;
            canvas.fill_path(&path, &p, resvg::tiny_skia::FillRule::Winding, Transform::identity(), None);
        }
        let b = svg_pixmap(svg, (d * 0.74) as u32)?;
        canvas.draw_pixmap((cx - b.width() as f32 / 2.0).round() as i32, (cy - b.height() as f32 / 2.0).round() as i32, b.as_ref(), &paint, Transform::identity(), None);
    }
    Some(([px as usize, px as usize], canvas.take()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_styles() {
        TESTING.store(true, Ordering::Relaxed);
        crate::win::material::configure(true, false);
        let a = Path::new(r"C:\Proyectos\Lince");
        set(a, Style { color: Some([10, 132, 255]), badge: Some("rust".into()), ..Default::default() });
        set(&a.join("docs"), Style { badge: Some("document".into()), ..Default::default() });
        let sp = spec(Path::new(r"c:\proyectos\LINCE\")).expect("estilo");
        assert_eq!(sp, "c=0a84ff|b=rust|");
        let (size, rgba) = render(&sp, 64).unwrap();
        assert_eq!(size, [64, 64]);
        assert!(rgba.chunks_exact(4).filter(|p| p[3] > 200).count() > 1200);
        // El centro lleva la insignia: no es el azul de la carpeta.
        let mid = (37 * 64 + 32) * 4;
        assert_ne!(&rgba[mid..mid + 3], &[10, 132, 255]);
        renamed(a, Path::new(r"C:\Proyectos\Lince 2"));
        assert!(get(a).is_none());
        assert!(get(Path::new(r"C:\Proyectos\Lince 2")).is_some());
        assert_eq!(get(Path::new(r"C:\Proyectos\Lince 2\docs")).unwrap().badge.as_deref(), Some("document"));
        set(Path::new(r"C:\Proyectos\Lince 2"), Style::default());
        set(Path::new(r"C:\Proyectos\Lince 2\docs"), Style::default());
        assert!(spec(Path::new(r"C:\Proyectos\Lince 2")).is_none());
    }

    /// Dibuja unas carpetas de muestra en `LINCE_CARPETAS=salida.png` (para revisarlas a ojo).
    #[test]
    #[ignore]
    fn muestra() {
        let Some(out) = std::env::var_os("LINCE_CARPETAS") else { return };
        crate::win::material::configure(true, false);
        let specs = ["", "c=0a84ff|", "c=34c759|b=image|", "b=rust|", "c=bf5af2|b=video|", "c=ff5f57|b=pdf|", "c=48484a|b=git|"];
        let px = 128u32;
        let mut img = image::RgbaImage::from_pixel(px * specs.len() as u32, px, image::Rgba([255, 255, 255, 255]));
        for (k, s) in specs.iter().enumerate() {
            let sp = if s.is_empty() { "c=fac442|".to_string() } else { s.to_string() };
            let (_, rgba) = render(&sp, px).unwrap();
            for (i, c) in rgba.chunks_exact(4).enumerate() {
                let (x, y) = (i as u32 % px, i as u32 / px);
                let a = c[3] as u32;
                let bg = |v: u8| (v as u32 + 255 * (255 - a) / 255).min(255) as u8;
                img.put_pixel(k as u32 * px + x, y, image::Rgba([bg(c[0]), bg(c[1]), bg(c[2]), 255]));
            }
        }
        img.save(out).unwrap();
    }
}
