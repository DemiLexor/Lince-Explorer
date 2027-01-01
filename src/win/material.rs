//! Iconos de archivo por extensión al estilo de Material Icon Theme (MIT, © Material Extensions;
//! ver assets/material-icons/LICENSE). Se dibujan desde SVG al tamaño pedido.

use std::sync::atomic::{AtomicU8, Ordering};

#[path = "material_map.rs"]
mod map;

const ON: u8 = 1;
const LIGHT: u8 = 2;
static FLAGS: AtomicU8 = AtomicU8::new(ON);

/// Se llama al empezar y cada vez que cambian el ajuste o el tema. Devuelve si cambió algo.
pub fn configure(on: bool, light: bool) -> bool {
    let f = if on { ON } else { 0 } | if light { LIGHT } else { 0 };
    FLAGS.swap(f, Ordering::Relaxed) != f
}

/// El SVG que le toca a esta extensión, si los iconos Material están puestos y hay uno.
pub fn svg_for(ext: &str) -> Option<&'static [u8]> {
    let f = FLAGS.load(Ordering::Relaxed);
    if f & ON == 0 || ext.is_empty() {
        return None;
    }
    let (_, dark, light) = map::ICONS[map::icon_for(ext)?];
    Some(if f & LIGHT != 0 { light.unwrap_or(dark) } else { dark })
}

/// Un icono por su nombre (para las insignias de carpetas), aunque los iconos Material estén quitados.
pub fn svg_named(name: &str) -> Option<&'static [u8]> {
    let light = FLAGS.load(Ordering::Relaxed) & LIGHT != 0;
    map::ICONS.iter().find(|(n, _, _)| *n == name).map(|(_, dark, l)| if light { l.unwrap_or(dark) } else { dark })
}

pub fn active_for(ext: &str) -> bool {
    svg_for(ext).is_some()
}

/// SVG → RGBA premultiplicado de `px`×`px`; el dibujo ocupa `fill` del lado (con margen alrededor,
/// para que en la vista de iconos no se vea más grande que los de Windows).
pub fn rasterize(svg: &[u8], px: u32, fill: f32) -> Option<([usize; 2], Vec<u8>)> {
    let tree = resvg::usvg::Tree::from_data(svg, &resvg::usvg::Options::default(), &resvg::usvg::Resolvers::default()).ok()?;
    let mut pm = resvg::tiny_skia::Pixmap::new(px, px)?;
    let s = tree.size();
    let k = px as f32 * fill / s.width().max(s.height());
    let (dx, dy) = ((px as f32 - s.width() * k) / 2.0, (px as f32 - s.height() * k) / 2.0);
    resvg::render(&tree, resvg::tiny_skia::Transform::from_row(k, 0.0, 0.0, k, dx, dy), &mut pm.as_mut());
    Some(([px as usize, px as usize], pm.take()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn iconos_material() {
        super::configure(true, false);
        for e in ["rs", "py", "js", "fbx", "glb", "3mf", "zip", "pdf", "md"] {
            let svg = super::svg_for(e).unwrap_or_else(|| panic!("sin icono para {e}"));
            let (size, rgba) = super::rasterize(svg, 64, 1.0).unwrap();
            assert_eq!(size, [64, 64]);
            assert!(rgba.chunks_exact(4).filter(|p| p[3] > 0).count() > 400, "{e} vacío");
        }
        assert!(super::svg_for("xyzxyz").is_none());
    }
}
