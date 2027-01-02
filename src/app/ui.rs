//! Lo que se dibuja, con el aspecto del Finder de macOS: ventana sin marco con los tres botones
//! de colores, barra lateral con secciones (Favoritos, Ubicaciones, Etiquetas), barra de
//! herramientas unificada, vista de iconos con miniaturas o de lista, barra de ruta y de estado.
//! Solo lee el estado y produce [`Action`]s.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Event, FontFamily, FontId, Galley, Id, Key, Layout,
    Margin, Modifiers, PointerButton, Pos2, Rect, ResizeDirection, RichText, Sense, Shadow, Stroke, StrokeKind,
    Ui, ViewportCommand, pos2, vec2,
};

use super::tab::{Mode, SortCol};
use super::{Action, ExplorerApp, icon_lookup};
use crate::core::format;
use crate::search::service::State;
use crate::settings::{Scope, TagDef, Theme, UiStyle, ViewMode};
use crate::win::drives::DriveKind;
use crate::win::icons::{IconKey, IconSize, has_thumbnail};

const ROW_H: f32 = 24.0;
pub(super) const ICON: f32 = 16.0;
pub(super) const TOOLBAR_H: f32 = 52.0;
pub(super) const CMDBAR_H: f32 = 44.0;
/// Franja de pestañas de arriba (también es la barra de título).
pub(super) const TABS_H: f32 = 40.0;
pub(super) const BIG: f32 = 64.0;
/// Tamaños de icono como los del Explorador de Windows (y los límites de Ctrl+rueda).
pub(super) const ICON_SIZES: [(f32, &str); 4] = [(192.0, "Iconos muy grandes"), (112.0, "Iconos grandes"), (64.0, "Iconos medianos"), (16.0, "Iconos pequeños")];
pub(super) const ICON_MIN: f32 = 16.0;
pub(super) const ICON_MAX: f32 = 192.0;

/// Medidas de la celda para un tamaño de icono: (ancho mínimo, alto, en fila). Con iconos
/// pequeños el nombre va al lado, como en Windows; si no, debajo en hasta dos líneas.
fn cell_metrics(s: f32) -> (f32, f32, bool) {
    if s < 32.0 { (240.0, (s + 8.0).max(24.0), true) } else { ((s + 48.0).max(96.0), s + 54.0, false) }
}

// --- Colores ---

/// Lo que define el aspecto: estilo, claro u oscuro, acento, esquinas y cristal.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub style: UiStyle,
    pub dark: bool,
    pub accent: [u8; 3],
    pub round: f32,
    /// Cuánto se transparenta la ventana (`None` = opaca).
    pub glass: Option<f32>,
    pub stripes: bool,
}

/// Colores y formas de la interfaz para un [`Look`].
#[derive(Clone)]
pub struct Palette {
    pub dark: bool,
    pub style: UiStyle,
    /// Multiplicador de las esquinas (el del estilo por el que elige el usuario).
    pub round: f32,
    /// La ventana deja ver el material de Windows detrás.
    pub glass: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub sidebar_sel: Color32,
    pub toolbar: Color32,
    pub tabs_bg: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub text3: Color32,
    pub accent: Color32,
    /// Texto encima del acento (botón principal).
    pub on_accent: Color32,
    pub sel: Color32,
    /// Texto de lo seleccionado (blanco en macOS; en WinUI y Material, el normal o el tonal).
    pub sel_text: Color32,
    pub sel_inactive: Color32,
    pub stripe: Color32,
    pub sep: Color32,
    pub control: Color32,
    pub control_hover: Color32,
    pub field: Color32,
    pub red: Color32,
    /// Fondo del panel de vista previa (un poco distinto de la lista, como en Reeder).
    pub preview_bg: Color32,
    /// Fondo de ventanas y menús (siempre opaco).
    pub window: Color32,
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Mezcla `a` con `b` (`t` = 0 todo `a`, 1 todo `b`).
pub(super) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn luma(c: Color32) -> f32 {
    (0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32) / 255.0
}

/// Un color con algo de transparencia (premultiplicado, como quiere egui).
fn alpha(c: Color32, a: f32) -> Color32 {
    let a = a.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a * 255.0).round() as u8)
}

impl Palette {
    pub fn new(look: Look) -> Palette {
        let c = Color32::from_rgb;
        let dark = look.dark;
        let seed = rgb(look.accent);
        let white = Color32::WHITE;
        let mut p = match look.style {
            UiStyle::Mac => {
                let accent = if dark { mix(seed, white, 0.08) } else { seed };
                if dark {
                    Palette {
                        dark, style: look.style, round: 1.0, glass: false,
                        bg: c(30, 30, 30), sidebar: c(40, 40, 42), sidebar_sel: c(70, 70, 74), toolbar: c(44, 44, 46), tabs_bg: c(32, 32, 34),
                        text: c(229, 229, 231), text2: c(152, 152, 157), text3: c(110, 110, 115),
                        accent, on_accent: white, sel: mix(seed, Color32::BLACK, 0.2), sel_text: white, sel_inactive: c(70, 70, 74),
                        stripe: c(36, 36, 37), sep: c(58, 58, 60), control: c(58, 58, 60), control_hover: c(72, 72, 75), field: c(54, 54, 57),
                        red: c(255, 69, 58), preview_bg: c(36, 36, 38), window: c(44, 44, 46),
                    }
                } else {
                    Palette {
                        dark, style: look.style, round: 1.0, glass: false,
                        bg: c(255, 255, 255), sidebar: c(239, 239, 242), sidebar_sel: c(218, 218, 223), toolbar: c(255, 255, 255), tabs_bg: c(228, 228, 231),
                        text: c(29, 29, 31), text2: c(110, 110, 115), text3: c(150, 150, 156),
                        accent, on_accent: white, sel: mix(seed, Color32::BLACK, 0.12), sel_text: white, sel_inactive: c(220, 220, 224),
                        stripe: c(245, 245, 247), sep: c(226, 226, 229), control: c(240, 240, 243), control_hover: c(226, 226, 231), field: c(236, 236, 240),
                        red: c(255, 59, 48), preview_bg: c(249, 249, 250), window: c(246, 246, 248),
                    }
                }
            }
            UiStyle::WinUi => {
                // Los tonos de Fluent 2 (WinUI 3): capas casi blancas o casi negras sobre Mica.
                if dark {
                    let accent = mix(seed, white, 0.35);
                    let bg = c(28, 28, 28);
                    Palette {
                        dark, style: look.style, round: 0.67, glass: false,
                        bg, sidebar: c(32, 32, 32), sidebar_sel: c(45, 45, 45), toolbar: c(43, 43, 43), tabs_bg: c(32, 32, 32),
                        text: c(255, 255, 255), text2: c(207, 207, 207), text3: c(150, 150, 150),
                        accent, on_accent: if luma(accent) > 0.55 { Color32::BLACK } else { white }, sel: mix(bg, seed, 0.28), sel_text: white, sel_inactive: c(50, 50, 50),
                        stripe: c(33, 33, 33), sep: c(56, 56, 56), control: c(45, 45, 45), control_hover: c(55, 55, 55), field: c(45, 45, 45),
                        red: c(255, 153, 164), preview_bg: c(32, 32, 32), window: c(44, 44, 44),
                    }
                } else {
                    let bg = c(255, 255, 255);
                    Palette {
                        dark, style: look.style, round: 0.67, glass: false,
                        bg, sidebar: c(249, 249, 249), sidebar_sel: c(234, 234, 234), toolbar: c(249, 249, 249), tabs_bg: c(238, 238, 238),
                        text: c(27, 27, 27), text2: c(96, 96, 96), text3: c(140, 140, 140),
                        accent: mix(seed, Color32::BLACK, 0.1), on_accent: white, sel: mix(bg, seed, 0.16), sel_text: c(27, 27, 27), sel_inactive: c(236, 236, 236),
                        stripe: c(250, 250, 250), sep: c(229, 229, 229), control: c(240, 240, 240), control_hover: c(230, 230, 230), field: c(255, 255, 255),
                        red: c(196, 43, 28), preview_bg: c(249, 249, 249), window: c(249, 249, 249),
                    }
                }
            }
            UiStyle::Material => {
                // Material 3: superficies tonales sacadas del acento (la «semilla»).
                if dark {
                    let base = c(20, 18, 24);
                    let t = |k: f32| mix(base, seed, k);
                    let primary = mix(seed, white, 0.45);
                    Palette {
                        dark, style: look.style, round: 1.5, glass: false,
                        bg: t(0.05), sidebar: t(0.09), sidebar_sel: t(0.38), toolbar: t(0.07), tabs_bg: t(0.04),
                        text: c(230, 225, 229), text2: c(202, 196, 208), text3: c(147, 143, 153),
                        accent: primary, on_accent: mix(seed, Color32::BLACK, 0.7), sel: t(0.38), sel_text: mix(white, seed, 0.12), sel_inactive: t(0.18),
                        stripe: t(0.07), sep: t(0.2), control: t(0.14), control_hover: t(0.22), field: t(0.16),
                        red: c(242, 184, 181), preview_bg: t(0.07), window: t(0.12),
                    }
                } else {
                    let t = |k: f32| mix(white, seed, k);
                    let primary = if luma(seed) > 0.6 { mix(seed, Color32::BLACK, 0.45) } else { seed };
                    Palette {
                        dark, style: look.style, round: 1.5, glass: false,
                        bg: t(0.025), sidebar: t(0.07), sidebar_sel: t(0.28), toolbar: t(0.045), tabs_bg: t(0.1),
                        text: mix(c(28, 27, 31), seed, 0.06), text2: mix(c(73, 69, 79), seed, 0.06), text3: c(121, 116, 126),
                        accent: primary, on_accent: white, sel: t(0.28), sel_text: mix(seed, Color32::BLACK, 0.65), sel_inactive: t(0.14),
                        stripe: t(0.05), sep: t(0.16), control: t(0.1), control_hover: t(0.17), field: t(0.12),
                        red: c(179, 38, 30), preview_bg: t(0.05), window: t(0.06),
                    }
                }
            }
        };
        p.round *= look.round;
        if !look.stripes {
            p.stripe = p.bg;
        }
        if let Some(g) = look.glass {
            // Lo de fondo se transparenta; lo que flota (menús, ventanas) sigue opaco.
            p.glass = true;
            let g = g.clamp(0.0, 1.0);
            let (tabs, side, tool, body) = match look.style {
                // Como Windows 11: la franja de pestañas es Mica pura; el resto, capas encima.
                UiStyle::WinUi => (1.0, 0.85 * g + 0.1, 0.55 * g, 0.5 * g),
                UiStyle::Material => (0.9 * g + 0.1, 0.8 * g + 0.1, 0.55 * g, 0.45 * g),
                // Liquid Glass: barra lateral y barras de cristal, la lista algo más sólida.
                UiStyle::Mac => (0.85 * g + 0.15, 0.9 * g + 0.1, 0.75 * g + 0.1, 0.5 * g),
            };
            p.tabs_bg = alpha(p.tabs_bg, 1.0 - tabs);
            p.sidebar = alpha(p.sidebar, 1.0 - side);
            p.toolbar = alpha(p.toolbar, 1.0 - tool);
            p.preview_bg = alpha(p.preview_bg, 1.0 - tool);
            p.bg = alpha(p.bg, 1.0 - body);
            p.stripe = alpha(p.stripe, 1.0 - body);
        }
        p
    }

    /// Radio de una esquina: `base` es el de macOS; cada estilo lo escala.
    pub fn r(&self, base: f32) -> f32 {
        (base * self.round).max(0.0)
    }

    pub fn cr(&self, base: f32) -> CornerRadius {
        CornerRadius::same(self.r(base).round().min(255.0) as u8)
    }

    /// Radio para algo de alto `h`: en Material, cápsula.
    pub fn pill(&self, base: f32, h: f32) -> f32 {
        if self.style == UiStyle::Material { (h / 2.0).min(self.r(base * 2.5)) } else { self.r(base) }
    }

    /// Fondo de una fila o un elemento seleccionado, según el estilo: macOS relleno de acento;
    /// WinUI gris suave con la barrita de acento a la izquierda; Material cápsula tonal.
    pub fn paint_selection(&self, p: &egui::Painter, rect: Rect, focused: bool, cr: Option<CornerRadius>) {
        match self.style {
            UiStyle::Mac => {
                p.rect_filled(rect, cr.unwrap_or(self.cr(5.0)), if focused { self.sel } else { self.sel_inactive });
            }
            UiStyle::WinUi => {
                p.rect_filled(rect, self.cr(6.0), if focused { self.sel } else { self.sel_inactive });
                let h = (rect.height() - 10.0).clamp(8.0, 16.0);
                let pill = Rect::from_center_size(pos2(rect.left() + 1.5, rect.center().y), vec2(3.0, h));
                p.rect_filled(pill, 1.5, if focused { self.accent } else { self.text3 });
            }
            UiStyle::Material => {
                p.rect_filled(rect, self.pill(8.0, rect.height()), if focused { self.sel } else { self.sel_inactive });
            }
        }
    }

    /// Fondo de algo bajo el ratón (filas, elementos de la barra lateral).
    pub fn paint_hover(&self, p: &egui::Painter, rect: Rect, color: Color32) {
        p.rect_filled(rect, if self.style == UiStyle::Material { self.pill(8.0, rect.height()) } else { self.r(6.0) }, color);
    }

    /// Los colores de lo seleccionado: (fondo, texto).
    pub fn selection(&self, focused: bool) -> (Color32, Color32) {
        match self.style {
            UiStyle::Mac if focused => (self.sel, self.sel_text),
            UiStyle::Mac => (self.sel_inactive, self.text),
            _ if focused => (self.sel, self.sel_text),
            _ => (self.sel_inactive, self.text),
        }
    }

    /// Relleno de cristal para lo que flota sobre las barras (Liquid Glass): blanco translúcido
    /// con un filo claro arriba.
    pub fn paint_glass(&self, p: &egui::Painter, rect: Rect, radius: f32) -> bool {
        if !(self.glass && self.style == UiStyle::Mac) {
            return false;
        }
        let (fill, edge) = if self.dark { (alpha(Color32::WHITE, 0.08), alpha(Color32::WHITE, 0.16)) } else { (alpha(Color32::WHITE, 0.5), alpha(Color32::WHITE, 0.9)) };
        p.rect_filled(rect.translate(vec2(0.0, 1.0)), radius, Color32::from_black_alpha(if self.dark { 40 } else { 14 }));
        p.rect_filled(rect, radius, fill);
        p.rect_stroke(rect, radius, Stroke::new(1.0, edge), StrokeKind::Inside);
        true
    }
}

pub(super) fn tag_color(t: &TagDef) -> Color32 {
    Color32::from_rgb(t.rgb[0], t.rgb[1], t.rgb[2])
}

// --- Fuentes y tema ---

pub(super) fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}
pub(super) fn glyph_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("iconos".into()))
}
pub(super) fn body(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn setup_fonts(ctx: &egui::Context) {
    // Solo fuentes de Windows: no se lleva ninguna dentro (las de egui tienen licencias que no son
    // de código abierto, y estas ya están en todos los equipos).
    let mut fonts = egui::FontDefinitions::empty();
    // Segoe UI (la más parecida a la San Francisco de macOS de las que trae Windows); detrás,
    // fuentes con chino/japonés/coreano y símbolos para que ningún nombre salga como cuadritos.
    let dir = std::env::var("WINDIR").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(r"C:\Windows")).join("Fonts");
    let mut load = |name: &str, files: &[&str]| -> bool {
        for f in files {
            // Proyectadas, no leídas: las de chino, japonés y coreano son ~45 MB.
            if let Some(bytes) = crate::win::mmap::map_forever(&dir.join(f)) {
                fonts.font_data.insert(name.into(), egui::FontData::from_static(bytes).into());
                return true;
            }
            if let Ok(bytes) = std::fs::read(dir.join(f)) {
                fonts.font_data.insert(name.into(), egui::FontData::from_owned(bytes).into());
                return true;
            }
        }
        false
    };
    // (Arial y Tahoma solo si faltara Segoe UI, para que siempre haya alguna)
    let regular = load("segoe", &["segoeui.ttf", "arial.ttf", "tahoma.ttf"]);
    let semi = load("segoe-sb", &["seguisb.ttf", "segoeuib.ttf"]);
    // Para el código: Cascadia Mono (Windows 11) o Consolas.
    let mono = load("mono", &["CascadiaMono.ttf", "consola.ttf", "cour.ttf"]);
    // Los iconos de línea de Windows 11 (Segoe Fluent Icons), parecidos a los SF Symbols.
    let icons = load("fluent", &["SegoeIcons.ttf", "segmdl2.ttf"]);
    let fallbacks: Vec<&str> = [
        ("yahei", "msyh.ttc"),
        ("malgun", "malgun.ttf"),
        ("yugothic", "YuGothR.ttc"),
        ("symbol", "seguisym.ttf"),
        ("emoji", "seguiemj.ttf"),
    ]
    .into_iter()
    .filter(|(n, f)| load(n, &[f]))
    .map(|(n, _)| n)
    .collect();

    let mut prop: Vec<String> = Vec::new();
    if regular {
        prop.push("segoe".into());
    }
    prop.extend(fallbacks.iter().map(|n| n.to_string()));
    let mut sb = Vec::new();
    if semi {
        sb.push("segoe-sb".to_string());
    }
    sb.extend(prop.iter().cloned());
    let mut ic = Vec::new();
    if icons {
        ic.push("fluent".to_string());
    }
    ic.extend(prop.iter().cloned());
    let mut mo = Vec::new();
    if mono {
        mo.push("mono".to_string());
    }
    mo.extend(prop.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, prop);
    fonts.families.insert(FontFamily::Monospace, mo);
    fonts.families.insert(FontFamily::Name("semibold".into()), sb);
    fonts.families.insert(FontFamily::Name("iconos".into()), ic);
    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, look: Look) -> Palette {
    let p = Palette::new(look);
    let dark = look.dark;
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.window;
    v.window_stroke = Stroke::new(1.0, p.sep);
    v.window_corner_radius = p.cr(12.0);
    v.menu_corner_radius = p.cr(8.0);
    v.window_shadow = Shadow { offset: [0, 10], blur: 34, spread: 0, color: Color32::from_black_alpha(if dark { 120 } else { 60 }) };
    v.popup_shadow = Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(if dark { 100 } else { 40 }) };
    v.extreme_bg_color = p.field;
    v.text_edit_bg_color = Some(p.field);
    v.faint_bg_color = p.stripe;
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.accent.gamma_multiply(if dark { 0.6 } else { 0.35 });
    v.selection.stroke = Stroke::new(1.0, p.text);
    v.text_cursor.stroke = Stroke::new(1.5, p.accent);
    v.override_text_color = None;
    v.weak_text_color = Some(p.text2);
    let w = &mut v.widgets;
    let wr = if p.style == UiStyle::Material { CornerRadius::same(((p.r(6.0)) * 2.0).min(14.0) as u8) } else { p.cr(6.0) };
    for (wv, fill) in [(&mut w.inactive, p.control), (&mut w.hovered, p.control_hover), (&mut w.active, p.control_hover), (&mut w.open, p.control_hover)] {
        wv.bg_fill = fill;
        wv.weak_bg_fill = fill;
        wv.bg_stroke = Stroke::NONE;
        wv.corner_radius = wr;
        wv.fg_stroke = Stroke::new(1.0, p.text);
        wv.expansion = 0.0;
    }
    if p.style == UiStyle::WinUi {
        // Los controles de WinUI llevan un filo fino.
        w.inactive.bg_stroke = Stroke::new(1.0, p.sep);
        w.hovered.bg_stroke = Stroke::new(1.0, p.sep);
    }
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.sep);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = p.cr(6.0);
    w.inactive.weak_bg_fill = Color32::TRANSPARENT; // botones sin fondo hasta pasar por encima
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 4.0);
        s.spacing.button_padding = vec2(8.0, 3.0);
        s.spacing.menu_margin = Margin::same(6);
        s.spacing.window_margin = Margin::same(18);
        s.spacing.interact_size.y = 22.0;
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        use egui::TextStyle as T;
        s.text_styles.insert(T::Body, body(13.0));
        s.text_styles.insert(T::Button, body(13.0));
        s.text_styles.insert(T::Small, body(11.0));
        s.text_styles.insert(T::Heading, semibold(15.0));
    });
    p
}

// --- Iconos de la barra de herramientas, dibujados a mano (nítidos a cualquier escala) ---

#[derive(Clone, Copy)]
pub(super) enum Ico {
    Back,
    Forward,
    Sidebar,
    Grid,
    List,
    Search,
    More,
    Tag,
    Close,
    /// Panel de vista previa (rectángulo con columna a la derecha).
    PreviewPane,
    /// Vista de columnas.
    Columns,
    /// Vista de galería (una imagen grande y una tira debajo).
    Gallery,
}

pub(super) fn draw_ico(p: &egui::Painter, c: Pos2, ico: Ico, color: Color32) {
    let s = Stroke::new(1.5, color);
    let pt = |x: f32, y: f32| pos2(c.x + x, c.y + y);
    match ico {
        Ico::Back => {
            p.line(vec![pt(3.0, -7.0), pt(-4.0, 0.0), pt(3.0, 7.0)], s);
        }
        Ico::Forward => {
            p.line(vec![pt(-3.0, -7.0), pt(4.0, 0.0), pt(-3.0, 7.0)], s);
        }
        Ico::Sidebar => {
            let r = Rect::from_center_size(c, vec2(18.0, 14.0));
            p.rect_stroke(r, 3.0, s, StrokeKind::Middle);
            p.vline(r.left() + 6.0, r.y_range(), s);
            for k in 0..3 {
                p.hline(r.left() + 2.0..=r.left() + 4.0, r.top() + 3.5 + k as f32 * 2.5, Stroke::new(1.0, color));
            }
        }
        Ico::Grid => {
            for (dx, dy) in [(-4.5, -4.5), (4.5, -4.5), (-4.5, 4.5), (4.5, 4.5)] {
                p.rect_stroke(Rect::from_center_size(pt(dx, dy), vec2(6.5, 6.5)), 1.5, s, StrokeKind::Middle);
            }
        }
        Ico::Columns => {
            let r = Rect::from_center_size(c, vec2(17.0, 12.0));
            p.rect_stroke(r, 2.0, s, StrokeKind::Middle);
            p.vline(c.x - 2.8, r.y_range(), s);
            p.vline(c.x + 2.8, r.y_range(), s);
        }
        Ico::Gallery => {
            let r = Rect::from_center_size(pt(0.0, -2.0), vec2(16.0, 10.0));
            p.rect_stroke(r, 2.0, s, StrokeKind::Middle);
            for k in [-6.0, 0.0, 6.0] {
                p.rect_filled(Rect::from_center_size(pt(k, 6.5), vec2(4.0, 3.0)), 0.8, color);
            }
        }
        Ico::List => {
            for k in [-5.0, 0.0, 5.0] {
                p.circle_filled(pt(-7.0, k), 1.3, color);
                p.hline(c.x - 3.5..=c.x + 8.0, c.y + k, s);
            }
        }
        Ico::Search => {
            p.circle_stroke(pt(-1.5, -1.5), 5.0, s);
            p.line_segment([pt(2.2, 2.2), pt(6.0, 6.0)], Stroke::new(1.8, color));
        }
        Ico::More => {
            for k in [-6.0, 0.0, 6.0] {
                p.circle_filled(pt(k, 0.0), 1.6, color);
            }
        }
        Ico::Tag => {
            p.line(vec![pt(-7.0, -2.0), pt(-2.0, -7.0), pt(6.0, -7.0), pt(6.0, 1.0), pt(1.0, 6.0), pt(-7.0, -2.0)].into_iter().collect::<Vec<_>>(), s);
            p.circle_stroke(pt(2.5, -3.5), 1.3, Stroke::new(1.2, color));
        }
        Ico::PreviewPane => {
            let r = Rect::from_center_size(c, vec2(18.0, 14.0));
            p.rect_stroke(r, 3.0, s, StrokeKind::Middle);
            p.vline(r.right() - 6.5, r.y_range(), s);
        }
        Ico::Close => {
            let s = Stroke::new(1.3, color);
            p.line_segment([pt(-3.5, -3.5), pt(3.5, 3.5)], s);
            p.line_segment([pt(3.5, -3.5), pt(-3.5, 3.5)], s);
        }
    }
}

/// Botón de icono de la barra: sin fondo hasta pasar por encima, como en macOS.
pub(super) fn tool_button(ui: &mut Ui, pal: &Palette, ico: Ico, enabled: bool, selected: bool, w: f32) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(w, 30.0), if enabled { Sense::click() } else { Sense::hover() });
    let rad = pal.pill(7.0, 28.0);
    if selected {
        if pal.style == UiStyle::Material {
            ui.painter().rect_filled(rect.shrink(1.0), rad, pal.sel);
        } else {
            ui.painter().rect_filled(rect.shrink(1.0), rad, pal.control_hover);
        }
    } else if enabled && r.hovered() {
        ui.painter().rect_filled(rect.shrink(1.0), rad, pal.control);
    }
    let color = if !enabled { pal.text3 } else if selected { pal.text } else { pal.text2 };
    draw_ico(ui.painter(), rect.center(), ico, color);
    r
}

/// Botón de la barra con un glifo de Segoe Fluent Icons (recargar, subir, ajustes…).
pub(super) fn glyph_button(ui: &mut Ui, pal: &Palette, glyph: char, enabled: bool, w: f32) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(w, 30.0), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && r.hovered() {
        ui.painter().rect_filled(rect.shrink(1.0), pal.pill(7.0, 28.0), if r.is_pointer_button_down_on() { pal.control_hover } else { pal.control });
    }
    let color = if enabled { pal.text2 } else { pal.text3 };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, glyph_font(15.0), color);
    r
}

/// Fila de menú con icono, título, explicación debajo y atajo a la derecha.
fn tool_row(ui: &mut Ui, pal: &Palette, glyph: char, title: &str, desc: &str, keys: &str) -> bool {
    let w = ui.available_width().max(320.0);
    let (rect, r) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
    if r.hovered() {
        ui.painter().rect_filled(rect, 6.0, pal.accent);
    }
    let (fg, fg2) = if r.hovered() { (Color32::WHITE, Color32::from_white_alpha(210)) } else { (pal.text, pal.text2) };
    let p = ui.painter();
    p.text(pos2(rect.left() + 16.0, rect.center().y), Align2::CENTER_CENTER, glyph, glyph_font(16.0), if r.hovered() { fg } else { pal.accent });
    p.text(pos2(rect.left() + 34.0, rect.top() + 12.0), Align2::LEFT_CENTER, title, body(13.0), fg);
    p.text(pos2(rect.left() + 34.0, rect.top() + 28.0), Align2::LEFT_CENTER, desc, body(11.0), fg2);
    if !keys.is_empty() {
        p.text(pos2(rect.right() - 8.0, rect.top() + 12.0), Align2::RIGHT_CENTER, keys, body(11.0), fg2);
    }
    r.clicked()
}

/// Texto en una línea recortado con "…" a `width`.
pub(super) fn galley_trunc(p: &egui::Painter, text: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping { max_width: width.max(1.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    p.layout_job(job)
}

/// Un clic sin teclas sobre el nombre de lo único que ya estaba seleccionado (no un doble clic).
fn slow_click_on(resp: &egui::Response, name: Rect, selected: bool, n_selected: usize, m: Modifiers) -> bool {
    selected
        && n_selected == 1
        && !m.any()
        && !resp.double_clicked()
        && resp.interact_pointer_pos().is_some_and(|p| name.is_positive() && name.expand2(vec2(4.0, 2.0)).contains(p))
}

pub(super) fn ctx_dark_selection(focused: bool, pal: &Palette) -> (Color32, Color32) {
    pal.selection(focused)
}

impl ExplorerApp {
    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut actions: Vec<Action> = Vec::new();

        if self.mini.is_some() {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(self.pal.bg)).show(ui, |ui| self.mini_ui(ui));
            return;
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if !dropped.is_empty() {
            self.dropped(dropped);
        }
        // Las zonas donde soltar se vuelven a apuntar al dibujar (lo de arriba usó las anteriores).
        super::dnd::begin_frame();
        self.slow_click_tick(&ctx);
        self.backdrop_tick();
        self.keyboard(&ctx, &mut actions);
        self.window_edges(&ctx);

        // Como el Explorador de Windows 11: pestañas arriba del todo, debajo la barra de
        // herramientas a todo el ancho, y luego la barra lateral.
        self.tab_bar(ui, &mut actions);
        self.toolbar(ui, &mut actions);
        self.command_bar(ui, &mut actions);
        if self.settings.sidebar {
            self.sidebar(ui, &mut actions);
        }
        self.sync_previews(&ctx);
        if self.settings.preview {
            self.preview_pane(ui, &mut actions);
        }
        let t = self.tab();
        if self.adv_search || matches!(t.mode, Mode::Search { .. }) || (!t.filter.is_empty() && !t.is_search()) {
            self.scope_bar(ui, &mut actions);
        }
        self.status_bar(ui, &mut actions);
        let bg = self.pal.bg;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(bg))
            .show(ui, |ui| self.central(ui, &mut actions));
        self.quick_look(&ctx, &mut actions);
        self.dialogs(&ctx);
        self.purge_tick();
        self.trash_dialog(&ctx);
        self.bulk_dialog(&ctx);
        self.palette_ui(&ctx);
        self.phone_window(&ctx, &mut actions);
        self.ops_panel(&ctx, &mut actions);
        self.prefs_window(&ctx, &mut actions);
        self.sheets(&ctx, &mut actions);
        self.rules_window(&ctx);
        self.versions_window(&ctx);
        self.vault_window(&ctx);
        self.organize_window(&ctx);
        self.smart_windows(&ctx);
        self.shelf_panel(&ctx, &mut actions);
        self.drag_frame(&ctx);

        for a in actions {
            self.apply(a);
        }
    }

    // --- Ventana sin marco: bordes para cambiar el tamaño ---

    fn window_edges(&self, ctx: &egui::Context) {
        let (maxed, full) = ctx.input(|i| (i.viewport().maximized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false)));
        if maxed || full {
            return;
        }
        let Some(pos) = ctx.input(|i| i.pointer.latest_pos()) else { return };
        let r = ctx.content_rect();
        let m = 5.0;
        let (l, rt, t, b) = (pos.x <= r.left() + m, pos.x >= r.right() - m, pos.y <= r.top() + m, pos.y >= r.bottom() - m);
        let dir = match (l, rt, t, b) {
            (true, _, true, _) => ResizeDirection::NorthWest,
            (_, true, true, _) => ResizeDirection::NorthEast,
            (true, _, _, true) => ResizeDirection::SouthWest,
            (_, true, _, true) => ResizeDirection::SouthEast,
            (true, ..) => ResizeDirection::West,
            (_, true, ..) => ResizeDirection::East,
            (_, _, true, _) => ResizeDirection::North,
            (.., true) => ResizeDirection::South,
            _ => return,
        };
        let icon = match dir {
            ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
            ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
            ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
            _ => CursorIcon::ResizeNeSw,
        };
        ctx.set_cursor_icon(icon);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
        }
    }

    /// Zona por la que se arrastra la ventana (y doble clic para maximizar).
    fn drag_area(ui: &mut Ui, rect: Rect, id: &str) {
        let r = ui.interact(rect, Id::unique(("arrastre", id)), Sense::click_and_drag());
        if r.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if r.double_clicked() {
            let maxed = ui.input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maxed));
        }
    }

    /// Cerrar, minimizar y maximizar: los tres círculos de colores de macOS.
    fn traffic_lights(ui: &mut Ui, origin: Pos2) {
        let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
        let group = Rect::from_min_size(origin, vec2(58.0, 16.0));
        let hover_group = ui.rect_contains_pointer(group.expand(4.0));
        let maxed = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        let colors = [Color32::from_rgb(255, 95, 87), Color32::from_rgb(254, 188, 46), Color32::from_rgb(40, 200, 64)];
        for (k, color) in colors.into_iter().enumerate() {
            let c = pos2(origin.x + 8.0 + k as f32 * 20.0, origin.y + 8.0);
            let rect = Rect::from_center_size(c, vec2(14.0, 14.0));
            let r = ui.interact(rect, Id::unique(("semaforo", k)), Sense::click());
            let fill = if focused || hover_group { color } else { Color32::from_gray(if ui.visuals().dark_mode { 80 } else { 205 }) };
            ui.painter().circle_filled(c, 6.0, fill);
            ui.painter().circle_stroke(c, 6.0, Stroke::new(0.6, Color32::from_black_alpha(40)));
            if hover_group {
                let s = Stroke::new(1.3, Color32::from_black_alpha(150));
                let p = ui.painter();
                match k {
                    0 => {
                        p.line_segment([c + vec2(-2.5, -2.5), c + vec2(2.5, 2.5)], s);
                        p.line_segment([c + vec2(2.5, -2.5), c + vec2(-2.5, 2.5)], s);
                    }
                    1 => {
                        p.hline(c.x - 3.0..=c.x + 3.0, c.y, s);
                    }
                    _ => {
                        p.hline(c.x - 3.0..=c.x + 3.0, c.y, s);
                        p.vline(c.x, c.y - 3.0..=c.y + 3.0, s);
                    }
                }
            }
            if r.clicked() {
                let cmd = match k {
                    0 => ViewportCommand::Close,
                    1 => ViewportCommand::Minimized(true),
                    _ => ViewportCommand::Maximized(!maxed),
                };
                ui.ctx().send_viewport_cmd(cmd);
            }
            let tip = ["Cerrar", "Minimizar", if maxed { "Restaurar" } else { "Maximizar" }][k];
            r.on_hover_text(tip);
        }
    }

    /// Minimizar, maximizar y cerrar al estilo de Windows, pegados a la derecha de `bar`.
    /// Devuelve el ancho que ocupan.
    fn window_buttons(ui: &mut Ui, pal: &Palette, bar: Rect) -> f32 {
        let maxed = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        let items = [
            ('\u{E8BB}', "Cerrar", ViewportCommand::Close),
            (if maxed { '\u{E923}' } else { '\u{E922}' }, if maxed { "Restaurar" } else { "Maximizar" }, ViewportCommand::Maximized(!maxed)),
            ('\u{E921}', "Minimizar", ViewportCommand::Minimized(true)),
        ];
        const W: f32 = 46.0;
        for (k, (glyph, tip, cmd)) in items.into_iter().enumerate() {
            let x = bar.right() - k as f32 * W;
            let rect = Rect::from_min_max(pos2(x - W, bar.top()), pos2(x, bar.bottom()));
            let r = ui.interact(rect, Id::unique(("ventana", k)), Sense::click());
            let close = k == 0;
            let mut color = pal.text2;
            if r.hovered() {
                ui.painter().rect_filled(rect, 0.0, if close { Color32::from_rgb(196, 43, 28) } else { pal.control_hover });
                if close {
                    color = Color32::WHITE;
                }
            }
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, glyph_font(10.0), color);
            if r.on_hover_text(tip).clicked() {
                ui.ctx().send_viewport_cmd(cmd);
            }
        }
        3.0 * W
    }

    // --- Teclado ---

    fn keyboard(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let text_focus = ctx.text_edit_focused();
        // Los atajos del portapapeles llegan como teclas (no se traducen): en un cuadro de
        // texto se convierten en copiar/pegar texto; fuera, son copiar/pegar archivos.
        if text_focus {
            ctx.input_mut(|i| {
                for e in i.events.iter_mut() {
                    if let Event::Key { key, pressed: true, modifiers, .. } = e
                        && modifiers.command
                    {
                        match key {
                            Key::C => *e = Event::Copy,
                            Key::X => *e = Event::Cut,
                            Key::V => {
                                if let Some(t) = crate::win::clipboard::get_text() {
                                    *e = Event::Paste(t.replace("\r\n", "\n"));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            });
        }
        if self.confirm_delete.is_some() || self.rename.is_some() || self.bulk.is_some() || self.palette.is_some() || self.prefs.open || self.tab_rename.is_some() || self.pack.is_some() || self.pw.is_some() || self.sync.is_some() || self.modal_tool_open() {
            return;
        }
        let km = std::mem::take(&mut self.keymap);
        let mut quit_early = false;
        ctx.input_mut(|i| {
            let mut k = |id: &str| km.pressed(i, id, text_focus);
            for (id, action) in [("connect", Action::ConnectServer), ("settings", Action::Settings), ("quit", Action::Quit)] {
                if k(id) {
                    actions.push(action);
                    quit_early = true;
                }
            }
            if quit_early {
                return;
            }
            if k("palette_cmds") {
                actions.push(Action::Palette(">".into()));
            } else if k("palette") {
                actions.push(Action::Palette(String::new()));
            }
            if k("goto") {
                self.address_edit = Some(self.tabs[self.active].path.display().to_string());
                self.focus_address = true;
            }
            if k("adv_search") {
                actions.push(Action::AdvancedSearch);
            }
            if k("search") {
                self.focus_search = true;
            }
            if k("new_tab") {
                actions.push(Action::NewTab);
            }
            if k("close_tab") {
                actions.push(Action::CloseTab(self.active));
            }
            if k("prev_tab") {
                let n = self.tabs.len();
                actions.push(Action::SelectTab((self.active + n - 1) % n));
            } else if k("next_tab") {
                actions.push(Action::SelectTab((self.active + 1) % self.tabs.len()));
            }
            if k("new_folder") {
                actions.push(Action::NewFolder);
            }
            if k("hidden") {
                self.settings.show_hidden = !self.settings.show_hidden;
                actions.push(Action::Refresh);
            }
            if k("preview") {
                self.settings.preview = !self.settings.preview;
                self.settings.save();
            }
            if k("sidebar") {
                self.settings.sidebar = !self.settings.sidebar;
                self.settings.save();
            }
            for (id, v) in [("view_icons", ViewMode::Icons), ("view_list", ViewMode::List), ("view_columns", ViewMode::Columns), ("view_gallery", ViewMode::Gallery)] {
                if k(id) {
                    actions.push(Action::SetView(v));
                }
            }
            for (id, action) in [("back", Action::Back), ("forward", Action::Forward), ("up", Action::Up), ("compare", Action::Compare), ("sync", Action::SyncSides), ("copy_other", Action::ToOtherSide(false)), ("move_other", Action::ToOtherSide(true)), ("refresh", Action::Refresh)] {
                if k(id) {
                    actions.push(action);
                }
            }
            if i.pointer.button_pressed(PointerButton::Extra1) {
                actions.push(Action::Back);
            }
            if i.pointer.button_pressed(PointerButton::Extra2) {
                actions.push(Action::Forward);
            }
        });
        if quit_early {
            self.keymap = km;
            return;
        }
        if text_focus || self.address_edit.is_some() {
            self.keymap = km;
            return;
        }
        let path = self.tabs[self.active].path.clone();
        if ctx.input_mut(|i| km.pressed(i, "disk_map", false)) {
            actions.push(Action::DiskMap(path.clone()));
        }
        if self.showing_disk_map() || self.showing_dupes() || self.phone.open {
            self.keymap = km;
            return;
        }
        let mut typed = String::new();
        let cols = self.grid_cols.max(1) as isize;
        ctx.input_mut(|i| {
            let mut k = |id: &str| km.pressed(i, id, false);
            for (id, action) in [
                ("open", Action::OpenSelected),
                ("back_list", Action::Back),
                ("shell_menu", Action::ShellMenu(Vec::new())),
                ("rename", Action::StartRename),
                ("delete", Action::AskDelete),
                ("recycle", Action::Recycle),
                ("copy_path", Action::CopyPath),
                ("copy", Action::Copy),
                ("cut", Action::Cut),
                ("paste", Action::Paste(path.clone())),
                ("split", Action::ToggleSplit),
                ("switch_pane", Action::SwitchPane),
                ("sizes", Action::FolderSizes),
                ("shelf_add", Action::ShelfAdd(Vec::new())),
                ("redo", Action::Redo),
                ("undo", Action::Undo),
            ] {
                if k(id) {
                    actions.push(action);
                }
            }
            if k("select_all") {
                self.tabs[self.active].select_all();
            }
            if k("quicklook") {
                // Vista rápida, como en el Finder.
                self.quicklook = !self.quicklook && !self.tabs[self.active].selected.is_empty();
            }
            if i.consume_key(Modifiers::NONE, Key::Escape) {
                if self.quicklook {
                    self.quicklook = false;
                } else if self.tabs[self.active].is_search() || !self.tabs[self.active].filter.is_empty() {
                    actions.push(Action::ClearSearch);
                } else {
                    self.tabs[self.active].selected.clear();
                }
            }
            if self.tabs[self.active].view_mode == ViewMode::Columns && !self.quicklook {
                if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
                    actions.push(Action::ColumnRight);
                }
                if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                    actions.push(Action::ColumnLeft);
                }
            }
            let t = &mut self.tabs[self.active];
            let grid = t.view_mode == ViewMode::Icons;
            let gallery = t.view_mode == ViewMode::Gallery;
            let page = if grid { cols * 4 } else if gallery { 10 } else { 20 };
            let mut keys = vec![(Key::ArrowDown, if grid { cols } else { 1 }), (Key::ArrowUp, if grid { -cols } else { -1 }), (Key::PageDown, page), (Key::PageUp, -page), (Key::End, 1 << 30), (Key::Home, -(1 << 30))];
            if grid || gallery || self.quicklook {
                keys.push((Key::ArrowRight, 1));
                keys.push((Key::ArrowLeft, -1));
            }
            for (key, delta) in keys {
                // egui compara las teclas «lógicamente» sin mirar Mayús: con NONE primero,
                // Mayús+↓ se tomaría como ↓ a secas.
                if i.consume_key(Modifiers::SHIFT, key) {
                    t.move_cursor(delta, true, false);
                } else if i.consume_key(Modifiers::COMMAND, key) {
                    t.move_cursor(delta, false, true);
                } else if i.consume_key(Modifiers::NONE, key) {
                    t.move_cursor(delta, false, false);
                }
            }
            if i.consume_key(Modifiers::COMMAND, Key::Space)
                && let Some(c) = t.cursor
            {
                t.click(c, true, false);
            }
            if !i.modifiers.command && !i.modifiers.alt {
                for e in &i.events {
                    if let Event::Text(s) = e {
                        typed.push_str(s);
                    }
                }
            }
        });
        self.keymap = km;
        if !typed.trim().is_empty() {
            self.typeahead(&typed);
        }
    }

    // --- Barra lateral ---

    fn sidebar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let res = egui::Panel::left("lateral")
            .resizable(true)
            .show_separator_line(true)
            .default_size(self.settings.sidebar_width)
            .size_range(160.0..=360.0)
            .frame(egui::Frame::new().fill(pal.sidebar).inner_margin(Margin { left: 10, right: 10, top: 0, bottom: 6 }))
            .show(ui, |ui| {
                ui.add_space(4.0);
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let cur = self.tabs[self.active].path.clone();
                    let cur_tag = self.tabs[self.active].tag();
                    let in_folder = !self.tabs[self.active].is_search();

                    if self.section(ui, "Favoritos") {
                        let mut places: Vec<(String, PathBuf, char, bool)> = self
                            .known
                            .iter()
                            .map(|(n, p)| (n.to_string(), p.clone(), known_glyph(n), false))
                            .collect();
                        for f in &self.settings.favorites {
                            let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| f.display().to_string());
                            places.push((name, f.clone(), '\u{E8B7}', true));
                        }
                        for (name, p, g, pinned) in places {
                            let r = side_item(ui, &pal, SideIcon::Glyph(g), &name, in_folder && cur == p).on_hover_text(p.display().to_string());
                            super::dnd::folder(ui, r.rect, p.clone());
                            if r.clicked() {
                                actions.push(Action::Navigate(p.clone()));
                            }
                            if r.middle_clicked() {
                                actions.push(Action::NewTabAt(p.clone()));
                            }
                            r.context_menu(|ui| {
                                if ui.button("Abrir en una pestaña nueva").clicked() {
                                    actions.push(Action::NewTabAt(p.clone()));
                                    ui.close();
                                }
                                if pinned && ui.button("Quitar de Favoritos").clicked() {
                                    actions.push(Action::Unpin(p.clone()));
                                    ui.close();
                                }
                            });
                        }
                    }

                    if self.section(ui, "Ubicaciones") {
                        let mode = self.tabs[self.active].mode.clone();
                        let place = |ui: &mut Ui, actions: &mut Vec<Action>, glyph: char, name: &str, path: &str, sel: bool| {
                            let r = side_item(ui, &pal, SideIcon::Glyph(glyph), name, sel);
                            if r.clicked() {
                                actions.push(Action::Navigate(PathBuf::from(path)));
                            }
                            if r.middle_clicked() {
                                actions.push(Action::NewTabAt(PathBuf::from(path)));
                            }
                            r
                        };
                        place(ui, actions, '\u{E7F8}', "Este equipo", super::places::COMPUTER, mode == Mode::Computer);
                        for d in self.drives.clone() {
                            let sel = in_folder && cur.starts_with(&d.root) && cur.components().count() == 1;
                            let frac = (d.total > 0).then(|| d.used_fraction());
                            let r = drive_item(ui, &pal, d.kind, &d.display_name(), frac, sel);
                            super::dnd::folder(ui, r.rect, d.root.clone());
                            let r = r.on_hover_text(format!("{} libres de {}", format::size_human(d.free), format::size_human(d.total)));
                            if r.clicked() {
                                actions.push(Action::Navigate(d.root.clone()));
                            }
                            if r.middle_clicked() {
                                actions.push(Action::NewTabAt(d.root.clone()));
                            }
                            r.context_menu(|ui| {
                                if ui.button("Abrir en una pestaña nueva").clicked() {
                                    actions.push(Action::NewTabAt(d.root.clone()));
                                    ui.close();
                                }
                                if ui.button("Ver uso del disco").clicked() {
                                    actions.push(Action::Navigate(d.root.clone()));
                                    actions.push(Action::DiskMap(d.root.clone()));
                                    ui.close();
                                }
                                if ui.button("Propiedades").clicked() {
                                    actions.push(Action::Properties(d.root.clone()));
                                    ui.close();
                                }
                            });
                        }
                        let r = place(ui, actions, '\u{E74D}', "Papelera", super::places::TRASH, mode == Mode::Trash);
                        super::dnd::trash(ui, r.rect);
                        r.context_menu(|ui| {
                            if ui.button("Vaciar la Papelera…").clicked() {
                                actions.push(Action::Navigate(PathBuf::from(super::places::TRASH)));
                                actions.push(Action::TrashEmpty);
                                ui.close();
                            }
                        });
                    }

                    if self.section(ui, "Red") {
                        let mut names: Vec<String> = self.settings.servers.clone();
                        for c in &self.computers {
                            if !names.iter().any(|x| x.eq_ignore_ascii_case(c)) {
                                names.push(c.clone());
                            }
                        }
                        let here = crate::win::network::server_in(&cur);
                        for name in names {
                            let p = PathBuf::from(format!(r"\\{name}"));
                            let sel = in_folder && crate::win::network::server_of(&cur).is_some_and(|s| s.eq_ignore_ascii_case(&name));
                            let r = side_item(ui, &pal, SideIcon::Glyph('\u{E977}'), &name, sel);
                            if here.as_deref().is_some_and(|h| h.eq_ignore_ascii_case(&name)) && !sel {
                                ui.painter().circle_filled(pos2(r.rect.right() - 10.0, r.rect.center().y), 3.0, pal.accent);
                            }
                            if r.clicked() {
                                actions.push(Action::Navigate(p.clone()));
                            }
                            if r.middle_clicked() {
                                actions.push(Action::NewTabAt(p.clone()));
                            }
                            let remembered = self.settings.servers.iter().any(|x| x.eq_ignore_ascii_case(&name));
                            r.context_menu(|ui| {
                                if ui.button("Abrir en una pestaña nueva").clicked() {
                                    actions.push(Action::NewTabAt(p.clone()));
                                    ui.close();
                                }
                                if remembered && ui.button("Quitar de la barra lateral").clicked() {
                                    actions.push(Action::ForgetServer(name.clone()));
                                    ui.close();
                                }
                            });
                        }
                        if side_item(ui, &pal, SideIcon::Glyph('\u{E710}'), "Conectarse a un servidor…", false).on_hover_text("\\\\equipo, \\\\IP o \\\\equipo\\carpeta (Ctrl+K)").clicked() {
                            actions.push(Action::ConnectServer);
                        }
                    }

                    if !self.settings.searches.is_empty() && self.section(ui, "Búsquedas") {
                        for (k, sv) in self.settings.searches.clone().iter().enumerate() {
                            let r = side_item(ui, &pal, SideIcon::Glyph('\u{E721}'), &sv.name, false).on_hover_text(format!("{}\n{}", sv.query, sv.path.display()));
                            if r.clicked() {
                                actions.push(Action::OpenSearch(k));
                            }
                            r.context_menu(|ui| {
                                if ui.button("Quitar de la barra lateral").clicked() {
                                    actions.push(Action::DeleteSearch(k));
                                    ui.close();
                                }
                            });
                        }
                    }

                    // Como las búsquedas: la sección aparece cuando se etiqueta algo, y solo con
                    // las etiquetas que están puestas (o la que se está viendo).
                    let used = self.tags.in_use() | cur_tag.map_or(0, |t| 1u64 << t.min(63));
                    if used != 0 && self.section(ui, "Etiquetas") {
                        for (k, t) in self.settings.tags.clone().iter().enumerate() {
                            if k >= 64 || used & (1u64 << k) == 0 {
                                continue;
                            }
                            let r = side_item(ui, &pal, SideIcon::Dot(tag_color(t)), &t.name, cur_tag == Some(k as u8));
                            if r.clicked() {
                                actions.push(Action::ShowTag(k as u8));
                            }
                        }
                    }
                });
            });
        let w = res.response.rect.width();
        if (w - self.settings.sidebar_width).abs() > 0.5 && !ui.input(|i| i.pointer.any_down()) {
            self.settings.sidebar_width = w;
            self.settings.save();
        }
    }

    /// Cabecera de sección plegable ("Favoritos", "Ubicaciones"…). Devuelve si está abierta.
    fn section(&mut self, ui: &mut Ui, title: &'static str) -> bool {
        ui.add_space(10.0);
        let id = Id::unique(("seccion", title));
        let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::click());
        ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, title, semibold(11.0), self.pal.text3);
        if r.hovered() {
            let c = pos2(rect.right() - 10.0, rect.center().y);
            let s = Stroke::new(1.3, self.pal.text3);
            if open {
                ui.painter().line(vec![c + vec2(-3.5, -1.5), c + vec2(0.0, 2.0), c + vec2(3.5, -1.5)], s);
            } else {
                ui.painter().line(vec![c + vec2(-1.5, -3.5), c + vec2(2.0, 0.0), c + vec2(-1.5, 3.5)], s);
            }
        }
        if r.clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_temp(id, open));
        }
        open
    }

    // --- Barra de herramientas unificada (como la del Finder) ---

    fn toolbar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        egui::Panel::top("barra")
            .exact_size(TOOLBAR_H)
            .show_separator_line(true)
            .frame(egui::Frame::new().fill(pal.toolbar).inner_margin(Margin { left: 10, right: 12, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                let full = ui.max_rect();
                Self::drag_area(ui, full, "barra");
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if tool_button(ui, &pal, Ico::Sidebar, true, false, 34.0).on_hover_text("Mostrar u ocultar la barra lateral (Ctrl+B)").clicked() {
                        self.settings.sidebar = !self.settings.sidebar;
                        self.settings.save();
                    }
                    ui.add_space(6.0);
                    let t = &self.tabs[self.active];
                    let can_back = !t.back.is_empty() || t.is_search();
                    let can_fwd = !t.fwd.is_empty();
                    // Atrás y adelante juntos en una cápsula.
                    let cap = Rect::from_min_size(ui.cursor().min + vec2(0.0, (ui.available_height() - 30.0) / 2.0), vec2(64.0, 30.0));
                    // Atrás y adelante: cápsula (de cristal con Liquid Glass; sin fondo en WinUI).
                    if !pal.paint_glass(ui.painter(), cap, 15.0) && pal.style != UiStyle::WinUi {
                        ui.painter().rect_filled(cap, 15.0, pal.control);
                    }
                    if tool_button(ui, &pal, Ico::Back, can_back, false, 32.0).on_hover_text("Atrás (Alt+←)").clicked() {
                        actions.push(Action::Back);
                    }
                    if tool_button(ui, &pal, Ico::Forward, can_fwd, false, 32.0).on_hover_text("Adelante (Alt+→)").clicked() {
                        actions.push(Action::Forward);
                    }
                    ui.add_space(4.0);
                    let t = &self.tabs[self.active];
                    let can_up = matches!(t.mode, Mode::Folder) && t.path.parent().is_some();
                    if glyph_button(ui, &pal, '\u{E74A}', can_up, 32.0).on_hover_text("Carpeta de arriba (Alt+↑)").clicked() {
                        actions.push(Action::Up);
                    }
                    if glyph_button(ui, &pal, '\u{E72C}', true, 32.0).on_hover_text("Recargar (F5)").clicked() {
                        actions.push(Action::Refresh);
                    }
                    ui.add_space(10.0);
                    let title = self.view_title();
                    // Lo que ocupa la parte derecha; si no cabe con el título, se compacta.
                    let buttons = 0.0;
                    let full_right = 200.0 + 6.0 * 38.0 + 150.0 + 40.0 + buttons;
                    let compact = ui.available_width() - full_right < 140.0;
                    self.compact_bar = compact;
                    // Con texto (o al escribir) el buscador se ensancha hasta 260.
                    let wide_search = !self.tabs[self.active].filter.is_empty() || ui.ctx().memory(|m| m.has_focus(Id::unique("buscar")));
                    let right_w = if compact { full_right - 108.0 - 50.0 } else { full_right } + if wide_search { if compact { 110.0 } else { 60.0 } } else { 0.0 };
                    let title_w = (ui.available_width() - right_w).max(40.0);
                    if self.address_edit.is_some() {
                        self.address_field(ui, title_w);
                    } else {
                        let g = galley_trunc(ui.painter(), &title, semibold(15.0), pal.text, title_w - 22.0);
                        let (tr, tresp) = ui.allocate_exact_size(vec2(g.size().x + 22.0, 30.0), Sense::click());
                        if tresp.hovered() {
                            ui.painter().rect_filled(tr.expand2(vec2(6.0, 0.0)), 6.0, pal.control_hover);
                        }
                        ui.painter().galley(pos2(tr.left(), tr.center().y - g.size().y / 2.0), g, pal.text);
                        ui.painter().text(pos2(tr.right() - 7.0, tr.center().y), Align2::CENTER_CENTER, '\u{E70D}', glyph_font(10.0), pal.text2);
                        let tresp = tresp.on_hover_text(format!("{}\nClic para escribir una ruta (Ctrl+L)", self.tabs[self.active].path.display()));
                        if tresp.clicked() {
                            self.address_edit = Some(self.tabs[self.active].path.display().to_string());
                            self.focus_address = true;
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        self.search_field(ui, actions);
                        ui.add_space(6.0);
                        self.more_menu(ui, actions);
                        self.tools_menu(ui, actions);
                        if glyph_button(ui, &pal, '\u{E713}', true, 34.0).on_hover_text("Configuración (Ctrl+,)").clicked() {
                            actions.push(Action::Settings);
                        }
                        let (glyph, tip, next) = if pal.dark { ('\u{E706}', "Cambiar a modo claro", Theme::Light) } else { ('\u{E708}', "Cambiar a modo oscuro", Theme::Dark) };
                        if glyph_button(ui, &pal, glyph, true, 34.0).on_hover_text(tip).clicked() {
                            actions.push(Action::SetTheme(next));
                        }
                        ui.add_space(4.0);
                        let on = self.settings.preview;
                        if tool_button(ui, &pal, Ico::PreviewPane, true, on, 34.0).on_hover_text("Panel de vista previa (Alt+P)").clicked() {
                            self.settings.preview = !on;
                            self.settings.save();
                        }
                        self.tag_menu(ui, actions);
                        ui.add_space(4.0);
                        // Selector de vista: iconos | lista | columnas | galería (o un solo botón con menú
                        // cuando la ventana es estrecha).
                        let view = self.tabs[self.active].view_mode;
                        if compact {
                            let ico = match view {
                                ViewMode::Icons => Ico::Grid,
                                ViewMode::List => Ico::List,
                                ViewMode::Columns => Ico::Columns,
                                ViewMode::Gallery => Ico::Gallery,
                            };
                            let r = tool_button(ui, &pal, ico, true, false, 36.0).on_hover_text("Cambiar la vista");
                            egui::Popup::menu(&r).show(|ui| {
                                self.icon_size_items(ui, actions);
                                ui.separator();
                                for (v, name, keys) in [(ViewMode::List, "Como lista", "Ctrl+2"), (ViewMode::Columns, "Como columnas", "Ctrl+3"), (ViewMode::Gallery, "Como galería", "Ctrl+4")] {
                                    if menu_check(ui, view == v, name, keys) {
                                        actions.push(Action::SetView(v));
                                    }
                                }
                            });
                            return;
                        }
                        let cap = Rect::from_min_size(pos2(ui.cursor().max.x - 144.0, ui.max_rect().center().y - 15.0), vec2(144.0, 30.0));
                        ui.painter().rect_filled(cap, 8.0, pal.control);
                        if tool_button(ui, &pal, Ico::Gallery, true, view == ViewMode::Gallery, 36.0).on_hover_text("Galería (Ctrl+4)").clicked() {
                            actions.push(Action::SetView(ViewMode::Gallery));
                        }
                        if tool_button(ui, &pal, Ico::Columns, true, view == ViewMode::Columns, 36.0).on_hover_text("Columnas (Ctrl+3)").clicked() {
                            actions.push(Action::SetView(ViewMode::Columns));
                        }
                        if tool_button(ui, &pal, Ico::List, true, view == ViewMode::List, 36.0).on_hover_text("Lista (Ctrl+2)").clicked() {
                            actions.push(Action::SetView(ViewMode::List));
                        }
                        if tool_button(ui, &pal, Ico::Grid, true, view == ViewMode::Icons, 36.0).on_hover_text("Iconos (Ctrl+1). Tamaño: Ctrl + rueda del ratón o el deslizador de abajo").clicked() {
                            actions.push(Action::SetView(ViewMode::Icons));
                        }
                    });
                });
            });
    }

    // --- Barra de comandos (como la del Explorador de Windows 11): Nuevo, cortar, copiar, pegar,
    // renombrar, compartir, eliminar, Ordenar, Ver, lo propio de lo elegido y Detalles ---

    fn command_bar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        egui::Panel::top("comandos")
            .exact_size(CMDBAR_H)
            .show_separator_line(true)
            .frame(egui::Frame::new().fill(pal.toolbar).inner_margin(Margin { left: 10, right: 12, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let t = self.tab();
                    let here = t.path.clone();
                    let folder = matches!(t.mode, Mode::Folder);
                    let sel = t.selected_paths();
                    let has_sel = !sel.is_empty();
                    let one = sel.len() == 1;
                    let in_trash = matches!(t.mode, Mode::Trash);
                    let ext = |p: &PathBuf| p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                    let images = has_sel && !crate::archive::is_inside(&here) && sel.iter().all(|p| matches!(ext(p).as_str(), "jpg" | "jpeg" | "png" | "bmp" | "tif" | "tiff" | "gif"));
                    let archive = one && crate::archive::is_archive_path(&sel[0]) && !sel[0].is_dir() && !crate::archive::is_vault(&sel[0]);
                    let vault = crate::archive::split(&here).map(|(a, _)| a).filter(|a| crate::archive::is_vault(a));
                    let smart = if in_trash || !folder { None } else { super::smart::current(&sel, &here, ui.ctx()) };

                    let r = cmd_button(ui, &pal, '\u{E710}', Some("Nuevo"), true, folder);
                    if self.demo_menu("nuevo") {
                        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&r));
                    }
                    egui::Popup::menu(&r).show(|ui| {
                        ui.set_min_width(220.0);
                        if menu_glyph(ui, &pal, '\u{E8B7}', "Carpeta", "Ctrl+Mayús+N") {
                            actions.push(Action::NewFolder);
                        }
                        if menu_glyph(ui, &pal, '\u{E8A5}', "Documento de texto", "") {
                            actions.push(Action::NewTextFile);
                        }
                        ui.separator();
                        if menu_glyph(ui, &pal, '\u{E72E}', "Bóveda cifrada…", "") {
                            actions.push(Action::NewVault);
                        }
                    });
                    cmd_sep(ui, &pal);
                    let can_edit = has_sel && !in_trash;
                    if cmd_button(ui, &pal, '\u{E8C6}', None, false, can_edit).on_hover_text("Cortar (Ctrl+X)").clicked() {
                        actions.push(Action::Cut);
                    }
                    if cmd_button(ui, &pal, '\u{E8C8}', None, false, can_edit).on_hover_text("Copiar (Ctrl+C)").clicked() {
                        actions.push(Action::Copy);
                    }
                    let can_paste = folder && crate::win::clipboard::has_files();
                    if cmd_button(ui, &pal, '\u{E77F}', None, false, can_paste).on_hover_text("Pegar (Ctrl+V)").clicked() {
                        actions.push(Action::Paste(here.clone()));
                    }
                    if cmd_button(ui, &pal, '\u{E8AC}', None, false, one && !in_trash).on_hover_text("Cambiar nombre (F2)").clicked() {
                        actions.push(Action::StartRename);
                    }
                    if cmd_button(ui, &pal, '\u{E72D}', None, false, can_edit).on_hover_text("Compartir").clicked() {
                        actions.push(Action::ShellVerb("Windows.ModernShare"));
                    }
                    if cmd_button(ui, &pal, '\u{E74D}', None, false, has_sel).on_hover_text("Eliminar (Supr)").clicked() {
                        actions.push(if in_trash { Action::AskDelete } else { Action::Recycle });
                    }
                    cmd_sep(ui, &pal);

                    let r = cmd_button(ui, &pal, '\u{E8CB}', Some("Ordenar"), true, true);
                    if self.demo_menu("ordenar") {
                        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&r));
                    }
                    egui::Popup::menu(&r).show(|ui| {
                        ui.set_min_width(220.0);
                        let (col, asc) = self.tabs[self.active].sort;
                        let mut cols = vec![(SortCol::Name, "Nombre"), (SortCol::Modified, "Fecha de modificación"), (SortCol::Type, "Tipo"), (SortCol::Size, "Tamaño")];
                        if self.tabs[self.active].is_search() {
                            cols.insert(0, (SortCol::Relevance, "Relevancia"));
                            cols.push((SortCol::Folder, "Carpeta"));
                        }
                        for (c, name) in cols {
                            if menu_check(ui, col == c, name, "") {
                                self.tabs[self.active].set_sort(c);
                            }
                        }
                        ui.separator();
                        for (a, name) in [(true, "Ascendente"), (false, "Descendente")] {
                            if menu_check(ui, asc == a, name, "") && asc != a {
                                // Volver a elegir la misma columna invierte el orden.
                                self.tabs[self.active].set_sort(col);
                            }
                        }
                    });
                    let r = cmd_button(ui, &pal, '\u{E8A9}', Some("Ver"), true, true);
                    if self.demo_menu("ver") {
                        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&r));
                    }
                    egui::Popup::menu(&r).show(|ui| {
                        ui.set_min_width(240.0);
                        self.icon_size_items(ui, actions);
                        ui.separator();
                        let view = self.tabs[self.active].view_mode;
                        for (v, name, keys) in [(ViewMode::List, "Lista", "Ctrl+2"), (ViewMode::Columns, "Columnas", "Ctrl+3"), (ViewMode::Gallery, "Galería", "Ctrl+4")] {
                            if menu_check(ui, view == v, name, keys) {
                                actions.push(Action::SetView(v));
                            }
                        }
                        ui.separator();
                        if menu_check(ui, self.settings.preview, "Panel de vista previa", "Alt+P") {
                            actions.push(Action::TogglePreview);
                        }
                        if menu_check(ui, self.settings.sidebar, "Barra lateral", "Ctrl+B") {
                            actions.push(Action::ToggleSidebar);
                        }
                        if menu_check(ui, self.settings.show_hidden, "Elementos ocultos", "Ctrl+H") {
                            actions.push(Action::ToggleHidden);
                        }
                    });

                    if cmd_button(ui, &pal, '\u{E8F1}', Some("Organizar"), false, folder && !in_trash && crate::archive::split(&here).is_none())
                        .on_hover_text("Crea una carpeta por tipo de archivo (pdf, html, jpg…) y mete ahí los archivos sueltos")
                        .clicked()
                    {
                        actions.push(Action::Organize);
                    }

                    // Lo propio de lo seleccionado, como en Windows. Si no cabe con texto, solo iconos.
                    let labels: &[&str] = if vault.is_some() {
                        &["Cerrar bóveda"]
                    } else if images && !in_trash {
                        if one { &["Establecer como fondo", "Girar a la izquierda", "Girar a la derecha"] } else { &["Girar a la izquierda", "Girar a la derecha"] }
                    } else if archive && !in_trash {
                        &["Extraer todo"]
                    } else {
                        &[]
                    };
                    let need: f32 = labels.iter().map(|l| cmd_width(ui, Some(l), false)).sum::<f32>()
                        + 13.0 * 2.0
                        + 38.0
                        + cmd_width(ui, Some("Detalles"), false)
                        + 8.0
                        + smart.as_ref().map_or(0.0, |s| cmd_width(ui, Some(super::smart::button_label(s).1), true));
                    let wide = ui.available_width() >= need;
                    let lab = |l: &'static str| if wide { Some(l) } else { None };
                    if images && !in_trash {
                        cmd_sep(ui, &pal);
                        if one && cmd_button(ui, &pal, '\u{E7F4}', lab("Establecer como fondo"), false, true).on_hover_text("Establecer como fondo").clicked() {
                            actions.push(Action::ShellVerb("setdesktopwallpaper"));
                        }
                        if cmd_button(ui, &pal, '\u{E7A7}', lab("Girar a la izquierda"), false, true).on_hover_text("Girar a la izquierda").clicked() {
                            actions.push(Action::ShellVerb("rotate270"));
                        }
                        if cmd_button(ui, &pal, '\u{E7A6}', lab("Girar a la derecha"), false, true).on_hover_text("Girar a la derecha").clicked() {
                            actions.push(Action::ShellVerb("rotate90"));
                        }
                    } else if archive && !in_trash {
                        cmd_sep(ui, &pal);
                        if cmd_button(ui, &pal, '\u{E8B7}', lab("Extraer todo"), false, true).on_hover_text("Extraer todo").clicked() {
                            actions.push(Action::Extract(sel[0].clone()));
                        }
                    }
                    if let Some(s) = &smart {
                        let (g, l) = super::smart::button_label(s);
                        let r = cmd_button(ui, &pal, g, Some(l), true, true);
                        if self.demo_menu("contextual") {
                            egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&r));
                        }
                        egui::Popup::menu(&r).show(|ui| {
                            ui.set_min_width(230.0);
                            super::smart::menu_items(ui, s, actions);
                        });
                    }
                    if let Some(v) = vault {
                        cmd_sep(ui, &pal);
                        if cmd_button(ui, &pal, '\u{E72E}', lab("Cerrar bóveda"), false, true).on_hover_text("Cierra la bóveda: para volver a entrar hará falta la contraseña").clicked() {
                            actions.push(Action::LockVault(v));
                        }
                    }
                    cmd_sep(ui, &pal);
                    let r = cmd_button(ui, &pal, '\u{E712}', None, false, true).on_hover_text("Ver más");
                    if self.demo_menu("vermas") {
                        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&r));
                    }
                    egui::Popup::menu(&r).show(|ui| {
                        ui.set_min_width(250.0);
                        if menu_glyph(ui, &pal, '\u{E8B3}', "Seleccionar todo", "Ctrl+A") {
                            self.tabs[self.active].select_all();
                        }
                        if menu_glyph(ui, &pal, '\u{E8E6}', "No seleccionar nada", "") {
                            actions.push(Action::SelectNone);
                        }
                        if menu_glyph(ui, &pal, '\u{E8B8}', "Invertir selección", "") {
                            actions.push(Action::InvertSelection);
                        }
                        ui.separator();
                        if menu_glyph(ui, &pal, '\u{E71B}', "Copiar ruta de acceso", "Ctrl+Mayús+C") {
                            actions.push(Action::CopyPath);
                        }
                        if has_sel && !in_trash && menu_glyph(ui, &pal, '\u{F012}', "Comprimir en ZIP…", "") {
                            actions.push(Action::CompressDialog);
                        }
                        if has_sel && !in_trash && !crate::archive::is_inside(&here) && menu_glyph(ui, &pal, '\u{E7B8}', "Añadir al estante", "Ctrl+Mayús+E") {
                            actions.push(Action::ShelfAdd(Vec::new()));
                        }
                        if one && sel[0].is_file() && menu_glyph(ui, &pal, '\u{E81C}', "Versiones anteriores…", "") {
                            actions.push(Action::Versions(sel[0].clone()));
                        }
                        let folder_target = if one && sel[0].is_dir() { Some(sel[0].clone()) } else if !has_sel && folder && here.is_dir() { Some(here.clone()) } else { None };
                        if let Some(f) = folder_target
                            && menu_glyph(ui, &pal, '\u{E790}', "Personalizar carpeta…", "")
                        {
                            actions.push(Action::CustomizeFolder(f));
                        }
                        if menu_glyph(ui, &pal, '\u{E756}', "Abrir terminal aquí", "") {
                            actions.push(Action::Terminal(here.clone()));
                        }
                        if menu_glyph(ui, &pal, '\u{E8A7}', "Más opciones de Windows…", "") {
                            actions.push(Action::ShellMenu(Vec::new()));
                        }
                        ui.separator();
                        let target = if one { sel[0].clone() } else { here.clone() };
                        if menu_glyph(ui, &pal, '\u{E946}', "Propiedades", "Alt+Enter") {
                            actions.push(Action::Properties(target));
                        }
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let on = self.settings.preview;
                        let r = cmd_button(ui, &pal, '\u{E8A1}', Some("Detalles"), false, true).on_hover_text("Panel de detalles y vista previa (Alt+P)");
                        if on {
                            ui.painter().rect_filled(Rect::from_center_size(pos2(r.rect.center().x, r.rect.bottom() - 2.0), vec2(16.0, 3.0)), 1.5, pal.accent);
                        }
                        if r.clicked() {
                            actions.push(Action::TogglePreview);
                        }
                    });
                });
            });
    }

    fn view_title(&self) -> String {
        let t = self.tab();
        match &t.mode {
            Mode::Search { query, .. } => format!("Buscando «{query}»"),
            Mode::Tag(k) => self.settings.tags.get(*k as usize).map_or("Etiqueta".into(), |t| t.name.clone()),
            Mode::Computer | Mode::Trash => t.title(),
            Mode::Folder => match self.drives.iter().find(|d| d.root == t.path) {
                Some(d) => d.display_name(),
                None => t.title(),
            },
        }
    }

    fn search_field(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let id = Id::unique("buscar");
        let focused = ui.ctx().memory(|m| m.has_focus(id));
        let w = if focused || !self.tabs[self.active].filter.is_empty() { 260.0 } else if self.compact_bar { 150.0 } else { 200.0 };
        let (rect, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
        let rad = pal.pill(8.0, rect.height());
        match pal.style {
            UiStyle::WinUi => {
                // Cuadro de texto de WinUI: filo fino y, con el foco, la raya de acento abajo.
                ui.painter().rect_filled(rect, rad, if focused { pal.bg } else { pal.field });
                ui.painter().rect_stroke(rect, rad, Stroke::new(1.0, pal.sep), StrokeKind::Inside);
                let line = Rect::from_min_max(pos2(rect.left() + rad, rect.bottom() - if focused { 2.0 } else { 1.0 }), pos2(rect.right() - rad, rect.bottom()));
                ui.painter().rect_filled(line, 0.0, if focused { pal.accent } else { pal.text3.gamma_multiply(0.6) });
            }
            _ => {
                if !pal.paint_glass(ui.painter(), rect, rad) {
                    ui.painter().rect_filled(rect, rad, pal.field);
                }
                if focused {
                    ui.painter().rect_stroke(rect.expand(1.5), rad + 1.5, Stroke::new(2.5, pal.accent.gamma_multiply(0.5)), StrokeKind::Outside);
                }
            }
        }
        draw_ico(ui.painter(), pos2(rect.left() + 16.0, rect.center().y), Ico::Search, pal.text2);
        let has_text = !self.tabs[self.active].filter.is_empty();
        // A la derecha del cuadro: el botón de filtros (búsqueda avanzada) y, con texto, borrar.
        let text_rect = Rect::from_min_max(pos2(rect.left() + 28.0, rect.top() + 6.0), pos2(rect.right() - if has_text { 52.0 } else { 30.0 }, rect.bottom() - 5.0));
        {
            let c = pos2(rect.right() - if has_text { 40.0 } else { 15.0 }, rect.center().y);
            let fr = ui.interact(Rect::from_center_size(c, vec2(22.0, 22.0)), id.with("filtros"), Sense::click());
            let on = self.adv_search;
            if on || fr.hovered() {
                ui.painter().rect_filled(Rect::from_center_size(c, vec2(22.0, 22.0)), 5.0, if on { pal.accent.gamma_multiply(0.18) } else { pal.control_hover });
            }
            ui.painter().text(c, Align2::CENTER_CENTER, '\u{E71C}', glyph_font(13.0), if on { pal.accent } else { pal.text2 });
            if fr.on_hover_text("Búsqueda avanzada: filtra por tipo, tamaño, fecha o texto dentro de los archivos (Ctrl+Mayús+F)").clicked() {
                actions.push(Action::AdvancedSearch);
            }
        }
        let t = &mut self.tabs[self.active];
        // En una Ui hija: así el cuadro de texto no mueve el resto de la barra.
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(Layout::left_to_right(Align::Center)));
        let r = child.add(
            egui::TextEdit::singleline(&mut t.filter).id(id).frame(egui::Frame::NONE).hint_text(RichText::new("Buscar").color(pal.text3)).desired_width(text_rect.width()),
        );
        if self.focus_search {
            self.focus_search = false;
            r.request_focus();
        }
        if r.changed() {
            self.filter_changed();
        }
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && self.settings.scope != Scope::ThisFolder {
            actions.push(Action::RunSearch);
        }
        if r.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            actions.push(Action::ClearSearch);
        }
        if has_text {
            let c = pos2(rect.right() - 14.0, rect.center().y);
            let cr = ui.interact(Rect::from_center_size(c, vec2(18.0, 18.0)), id.with("borrar"), Sense::click());
            ui.painter().circle_filled(c, 7.0, if cr.hovered() { pal.text2 } else { pal.text3 });
            draw_ico(ui.painter(), c, Ico::Close, pal.field);
            if cr.clicked() {
                actions.push(Action::ClearSearch);
            }
        }
    }

    /// Botón de etiqueta: pone o quita colores a lo seleccionado.
    fn tag_menu(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let has_sel = !self.tab().selected.is_empty();
        let r = tool_button(ui, &pal, Ico::Tag, has_sel, false, 34.0).on_hover_text("Etiquetas");
        let paths = self.tab().selected_paths();
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(180.0);
            tag_rows(ui, &self.settings.tags, &self.tags, &paths, actions);
        });
    }

    /// Los tamaños de icono de Windows; elegir uno pasa a la vista de iconos.
    fn icon_size_items(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let icons = self.tabs[self.active].view_mode == ViewMode::Icons;
        let cur = self.settings.icon_px;
        // El más cercano al tamaño actual sale marcado (con Ctrl+rueda puede quedar entre dos).
        let near = ICON_SIZES.iter().map(|(s, _)| *s).min_by(|a, b| (a - cur).abs().total_cmp(&(b - cur).abs())).unwrap_or(64.0);
        for (px, name) in ICON_SIZES {
            if menu_check(ui, icons && px == near, name, "") {
                self.settings.icon_px = px;
                self.settings.save();
                if !icons {
                    actions.push(Action::SetView(ViewMode::Icons));
                }
            }
        }
        ui.label(RichText::new("También con Ctrl + rueda del ratón").font(body(11.0)).color(self.pal.text3));
    }

    /// Herramientas a la vista, cada una con una línea que dice para qué sirve.
    fn tools_menu(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let r = glyph_button(ui, &pal, '\u{E90F}', true, 34.0).on_hover_text("Herramientas");
        if self.demo_menu("herramientas") {
            egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&r));
        }
        let here = self.tab().path.clone();
        let split = self.split.is_some();
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(340.0);
            ui.label(RichText::new("Herramientas").font(semibold(12.0)).color(pal.text3));
            let mut items: Vec<(char, &str, &str, &str, Option<Action>)> = vec![
                ('\u{E71C}', "Búsqueda avanzada", "Busca por tipo, tamaño, fecha o texto dentro de los archivos", "Ctrl+Mayús+F", Some(Action::AdvancedSearch)),
                ('\u{E8C8}', "Buscar duplicados", "Encuentra archivos repetidos en esta carpeta y libera espacio", "", Some(Action::FindDuplicatesHere)),
                ('\u{EB05}', "Uso del disco", "Mapa de lo que más ocupa en esta carpeta", "Ctrl+Mayús+U", Some(Action::DiskMap(here.clone()))),
                ('\u{E8EF}', "Calcular tamaños de carpetas", "Muestra cuánto pesa cada carpeta en la lista", "Ctrl+Mayús+S", Some(Action::FolderSizes)),
                ('\u{E89A}', if split { "Quitar la vista doble" } else { "Vista doble" }, "Dos carpetas lado a lado para copiar, mover o comparar", "Ctrl+D", Some(Action::ToggleSplit)),
            ];
            if split {
                items.push(('\u{E8AB}', "Comparar las dos carpetas", "Marca lo que falta o es distinto en cada lado", "", Some(Action::Compare)));
                items.push(('\u{E895}', "Sincronizar", "Copia lo que falta para que las dos queden iguales", "", Some(Action::SyncSides)));
            }
            let one_file = {
                let s = self.tab().selected_paths();
                s.len() == 1 && s[0].is_file()
            };
            items.push(('\u{E7B8}', if self.shelf.open { "Esconder el estante" } else { "Estante" }, "Junta archivos de varias carpetas y suéltalos todos en otra", "Ctrl+Mayús+E", Some(Action::ShelfToggle)));
            items.push(('\u{E945}', "Reglas automáticas", "Ordena sola una carpeta: «los PDF de Descargas a Documentos\\PDF»", "", Some(Action::Rules)));
            items.push(('\u{E72E}', "Nueva bóveda cifrada", "Una carpeta con contraseña que se abre como cualquier otra", "", Some(Action::NewVault)));
            if one_file {
                items.push(('\u{E81C}', "Versiones anteriores", "Recupera cómo era este archivo antes (Historial de archivos)", "", Some(Action::Versions(PathBuf::new()))));
            }
            items.extend([
                ('\u{E8EA}', "Teléfono por wifi", "Pasa archivos entre el teléfono y el PC con un código QR", "", Some(Action::PhoneReceive)),
                ('\u{E968}', "Conectarse a un servidor", "Abre carpetas compartidas de otros equipos de la red", "Ctrl+K", Some(Action::ConnectServer)),
                ('\u{E756}', "Abrir terminal aquí", "Una consola en la carpeta actual", "", Some(Action::Terminal(here.clone()))),
                ('\u{E765}', "Todas las acciones…", "Escribe lo que quieres hacer y elige", "Ctrl+P", Some(Action::Palette(String::new()))),
            ]);
            for (glyph, title, desc, keys, action) in items {
                if tool_row(ui, &pal, glyph, title, desc, keys) {
                    if let Some(a) = action {
                        actions.push(a);
                    }
                    ui.close();
                }
            }
        });
    }

    fn more_menu(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let r = tool_button(ui, &pal, Ico::More, true, false, 34.0).on_hover_text("Más opciones");
        if self.demo_menu("mas") {
            egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&r));
        }
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(230.0);
            let here = self.tabs[self.active].path.clone();
            if menu_item(ui, "Nueva carpeta", "Ctrl+Mayús+N") {
                actions.push(Action::NewFolder);
            }
            if menu_item(ui, "Nueva pestaña", "Ctrl+T") {
                actions.push(Action::NewTab);
            }
            if menu_item(ui, "Ir a la carpeta…", "Ctrl+L") {
                self.address_edit = Some(here.display().to_string());
                self.focus_address = true;
            }
            if menu_item(ui, "Configuración…", "Ctrl+,") {
                actions.push(Action::Settings);
            }
            ui.separator();
            let view = self.tabs[self.active].view_mode;
            if menu_check(ui, view == ViewMode::Icons, "Como iconos", "Ctrl+1") {
                actions.push(Action::SetView(ViewMode::Icons));
            }
            ui.menu_button("Tamaño de los iconos", |ui| {
                self.icon_size_items(ui, actions);
            });
            if menu_check(ui, view == ViewMode::List, "Como lista", "Ctrl+2") {
                actions.push(Action::SetView(ViewMode::List));
            }
            if menu_check(ui, view == ViewMode::Columns, "Como columnas", "Ctrl+3") {
                actions.push(Action::SetView(ViewMode::Columns));
            }
            if menu_check(ui, view == ViewMode::Gallery, "Como galería", "Ctrl+4") {
                actions.push(Action::SetView(ViewMode::Gallery));
            }
            ui.separator();
            if menu_check(ui, self.split.is_some(), "Vista doble", "Ctrl+D") {
                actions.push(Action::ToggleSplit);
            }
            if menu_check(ui, self.settings.sidebar, "Barra lateral", "Ctrl+B") {
                self.settings.sidebar = !self.settings.sidebar;
                self.settings.save();
            }
            if menu_check(ui, self.settings.preview, "Panel de vista previa", "Alt+P") {
                self.settings.preview = !self.settings.preview;
                self.settings.save();
            }
            if menu_check(ui, self.settings.path_bar, "Barra de ruta", "") {
                self.settings.path_bar = !self.settings.path_bar;
                self.settings.save();
            }
            if menu_check(ui, self.settings.show_hidden, "Elementos ocultos", "Ctrl+H") {
                self.settings.show_hidden = !self.settings.show_hidden;
                actions.push(Action::Refresh);
                self.settings.save();
            }
            ui.menu_button("Apariencia", |ui| {
                for (th, name) in [(Theme::Light, "Clara"), (Theme::Dark, "Oscura"), (Theme::System, "Como Windows")] {
                    if menu_check(ui, self.settings.theme == th, name, "") {
                        actions.push(Action::SetTheme(th));
                    }
                }
            });
            let idx = self.settings.index_drives;
            if menu_check(ui, idx, "Indexar las unidades", "") {
                self.set_index(!idx);
            }
            ui.separator();
            if menu_item(ui, "Acerca de Lince Explorer", "") {
                self.show_about = true;
            }
            if menu_item(ui, "Salir del todo", "Ctrl+Q") {
                actions.push(Action::Quit);
            }
        });
    }

    // --- Pestañas (solo con más de una, como en el Finder) ---

    fn tab_bar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        egui::Panel::top("pestañas").exact_size(TABS_H).show_separator_line(false).frame(egui::Frame::new().fill(pal.tabs_bg)).show(ui, |ui| {
            let full = ui.max_rect();
            // Lo que no es pestaña ni botón mueve la ventana (y doble clic la maximiza).
            Self::drag_area(ui, full, "pestañas");
            let mut left = full.left() + 8.0;
            let mut right = full.right() - 40.0;
            if self.settings.controls_right {
                right -= Self::window_buttons(ui, &pal, full);
            } else {
                Self::traffic_lights(ui, pos2(full.left() + 12.0, full.center().y - 6.0));
                left = full.left() + 86.0;
            }
            let n = self.tabs.len();
            const PIN_W: f32 = 46.0;
            const PLUS_W: f32 = 36.0;
            let pinned = self.tabs.iter().filter(|t| t.pinned).count();
            let room = (right - left - PLUS_W - pinned as f32 * PIN_W).max(0.0);
            let w = (room / (n - pinned).max(1) as f32).clamp(90.0, 240.0);
            let top = full.top() + 6.0;
            let mut x = left;
            let mut rects = Vec::with_capacity(n);
            for t in &self.tabs {
                let tw = if t.pinned { PIN_W } else { w };
                rects.push(Rect::from_min_max(pos2(x, top), pos2(x + tw, full.bottom())));
                x += tw;
            }
            let mut dragging: Option<(usize, f32)> = None;
            let k = pal.r(8.0).round().min(14.0) as u8;
            let round = CornerRadius { nw: k, ne: k, sw: 0, se: 0 };
            for i in 0..n {
                let rect = rects[i];
                let id = self.tabs[i].id;
                let r = ui.interact(rect, Id::unique(("pestaña", id)), Sense::click_and_drag());
                if matches!(self.tabs[i].mode, Mode::Folder) {
                    super::dnd::folder(ui, rect, self.tabs[i].path.clone());
                }
                let active = i == self.active;
                let hover = r.contains_pointer();
                if active {
                    ui.painter().rect_filled(rect, round, pal.toolbar);
                } else if hover {
                    ui.painter().rect_filled(rect.shrink2(vec2(2.0, 0.0)).with_max_y(rect.bottom() - 3.0), CornerRadius::same(6), pal.control_hover);
                } else if i + 1 < n && i + 1 != self.active && !rects[i + 1].contains(ui.input(|inp| inp.pointer.hover_pos()).unwrap_or_default()) {
                    // Raya fina entre dos pestañas de fondo, como en Windows 11.
                    ui.painter().vline(rect.right(), rect.center().y - 8.0..=rect.center().y + 8.0, Stroke::new(1.0, pal.sep));
                }
                if r.dragged() && r.drag_delta().x.abs() + r.drag_delta().y.abs() > 0.0
                    && let Some(p) = r.interact_pointer_pos()
                {
                    dragging = Some((i, p.x));
                }
                if r.drag_stopped()
                    && let Some(p) = ui.input(|inp| inp.pointer.interact_pos())
                {
                    let to = rects.iter().position(|q| p.x < q.right()).unwrap_or(n - 1);
                    if to != i {
                        actions.push(Action::MoveTab(i, to));
                    }
                }
                let color = if active { pal.text } else { pal.text2 };
                let editing = self.tab_rename.as_ref().is_some_and(|(tid, _)| *tid == id);
                if editing {
                    let (_, text) = self.tab_rename.as_mut().unwrap();
                    let er = rect.shrink2(vec2(10.0, 5.0));
                    let te = ui.put(er, egui::TextEdit::singleline(text).id(Id::unique("nombre-pestaña")).font(body(12.0)).desired_width(er.width()));
                    if !te.has_focus() && !te.lost_focus() {
                        te.request_focus();
                    }
                    let (enter, esc) = ui.input(|inp| (inp.key_pressed(Key::Enter), inp.key_pressed(Key::Escape)));
                    if te.lost_focus() || enter || esc {
                        let (_, text) = self.tab_rename.take().unwrap();
                        if !esc {
                            let t = &mut self.tabs[i];
                            let text = text.trim().to_string();
                            t.label = (!text.is_empty() && text != t.title()).then_some(text);
                            self.save_session();
                        }
                    }
                    continue;
                }
                // Icono de la carpeta.
                let t = &self.tabs[i];
                let key = IconKey::for_entry(t.path.parent().unwrap_or(&t.path), &t.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), true, "");
                let ico_c = if t.pinned { rect.center() } else { pos2(rect.left() + 20.0, rect.center().y) };
                if let Some(tex) = self.icon(&key) {
                    ui.painter().image(tex, Rect::from_center_size(ico_c, vec2(16.0, 16.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                if !self.tabs[i].pinned {
                    let show_x = (active || hover) && dragging.is_none();
                    let title = self.title_of(&self.tabs[i]);
                    let tw = rect.width() - 36.0 - if show_x { 30.0 } else { 10.0 };
                    let g = galley_trunc(ui.painter(), &title, if active { semibold(12.0) } else { body(12.0) }, color, tw);
                    ui.painter().galley(pos2(rect.left() + 36.0, rect.center().y - g.size().y / 2.0), g, color);
                    if show_x {
                        let c = pos2(rect.right() - 18.0, rect.center().y);
                        let cr = ui.interact(Rect::from_center_size(c, vec2(22.0, 22.0)), Id::unique(("cerrar", id)), Sense::click());
                        if cr.hovered() {
                            ui.painter().rect_filled(Rect::from_center_size(c, vec2(22.0, 22.0)), 4.0, pal.control_hover);
                        }
                        ui.painter().text(c, Align2::CENTER_CENTER, '\u{E8BB}', glyph_font(9.0), pal.text2);
                        if cr.on_hover_text("Cerrar pestaña (Ctrl+W)").clicked() {
                            actions.push(Action::CloseTab(i));
                            continue;
                        }
                    }
                }
                let t = &self.tabs[i];
                let tip = if t.pinned || t.label.is_some() { format!("{}\n{}", self.title_of(t), t.path.display()) } else { t.path.display().to_string() };
                let r = r.on_hover_text(tip);
                if r.clicked() {
                    actions.push(Action::SelectTab(i));
                }
                if r.double_clicked() {
                    actions.push(Action::RenameTab(i));
                }
                if r.middle_clicked() {
                    actions.push(Action::CloseTab(i));
                }
                let (is_pinned, has_label) = (self.tabs[i].pinned, self.tabs[i].label.is_some());
                r.context_menu(|ui| {
                    if ui.button(if is_pinned { "No fijar" } else { "Fijar pestaña" }).clicked() {
                        actions.push(Action::PinTab(i));
                        ui.close();
                    }
                    if ui.button("Cambiar el nombre…").clicked() {
                        actions.push(Action::RenameTab(i));
                        ui.close();
                    }
                    if has_label && ui.button("Quitar el nombre").clicked() {
                        self.tabs[i].label = None;
                        self.save_session();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Duplicar pestaña").clicked() {
                        actions.push(Action::NewTabAt(self.tabs[i].path.clone()));
                        ui.close();
                    }
                    if !is_pinned && ui.button("Cerrar pestaña").clicked() {
                        actions.push(Action::CloseTab(i));
                        ui.close();
                    }
                    if n > 1 && ui.button("Cerrar las demás").clicked() {
                        let keep = self.tabs[i].id;
                        for k in (0..n).rev() {
                            if self.tabs[k].id != keep && !self.tabs[k].pinned {
                                actions.push(Action::CloseTab(k));
                            }
                        }
                        ui.close();
                    }
                });
            }
            // Mientras se arrastra: una raya azul donde caerá.
            if let Some((from, px)) = dragging {
                let to = rects.iter().position(|q| px < q.right()).unwrap_or(n - 1);
                if to != from {
                    let xline = if to > from { rects[to].right() } else { rects[to].left() };
                    ui.painter().vline(xline, rects[to].y_range().shrink(4.0), Stroke::new(2.5, pal.accent));
                }
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            // "+" justo después de la última pestaña.
            let prect = Rect::from_center_size(pos2(x + 4.0 + PLUS_W / 2.0, top + (full.bottom() - top) / 2.0), vec2(30.0, 28.0));
            let pr = ui.interact(prect, Id::unique("pestaña+"), Sense::click());
            if pr.hovered() {
                ui.painter().rect_filled(prect, 6.0, pal.control_hover);
            }
            ui.painter().text(prect.center(), Align2::CENTER_CENTER, '\u{E710}', glyph_font(12.0), pal.text2);
            if pr.on_hover_text("Nueva pestaña (Ctrl+T)").clicked() {
                actions.push(Action::NewTab);
            }
        });
    }

    // --- Barra de alcance de la búsqueda ("Buscar: Este Mac | Carpeta") ---

    fn scope_bar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let filters = self.adv_search;
        egui::Panel::top("alcance")
            .exact_size(if filters { 66.0 } else { 32.0 })
            .show_separator_line(true)
            .frame(egui::Frame::new().fill(pal.toolbar).inner_margin(Margin::symmetric(14, 0)))
            .show(ui, |ui| {
                let full = ui.max_rect();
                let row1 = Rect::from_min_size(full.min, vec2(full.width(), 32.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(row1).layout(Layout::left_to_right(Align::Center)), |ui| {
                    ui.label(RichText::new("Buscar:").font(semibold(12.0)).color(pal.text2));
                    let place = {
                        let p = &self.tabs[self.active].path;
                        p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string())
                    };
                    let cur = self.settings.scope;
                    for (scope, label) in [
                        (Scope::Everywhere, "Este equipo".to_string()),
                        (Scope::Subfolders, format!("«{}»", truncate(&place, 30))),
                        (Scope::ThisFolder, "Solo esta carpeta".to_string()),
                    ] {
                        let sel = cur == scope;
                        let g = ui.painter().layout_no_wrap(label, body(12.0), if sel { pal.text } else { pal.text2 });
                        let (rect, r) = ui.allocate_exact_size(vec2(g.size().x + 20.0, 22.0), Sense::click());
                        if sel {
                            ui.painter().rect_filled(rect, 6.0, pal.sel_inactive);
                        } else if r.hovered() {
                            ui.painter().rect_filled(rect, 6.0, pal.control);
                        }
                        ui.painter().galley(rect.center() - g.size() / 2.0, g, pal.text);
                        if r.clicked() && !sel {
                            actions.push(Action::SetScope(scope));
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Cerrar la barra: termina la búsqueda y oculta los filtros.
                        if glyph_button(ui, &pal, '\u{E711}', true, 26.0).on_hover_text("Cerrar la búsqueda (Esc)").clicked() {
                            self.adv_search = false;
                            actions.push(Action::ClearSearch);
                        }
                        ui.add_space(4.0);
                        let label = if filters { "Filtros ▴" } else { "Filtros ▾" };
                        let g = ui.painter().layout_no_wrap(label.to_string(), body(12.0), if filters { pal.accent } else { pal.text2 });
                        let (rect, r) = ui.allocate_exact_size(vec2(g.size().x + 18.0, 22.0), Sense::click());
                        if r.hovered() {
                            ui.painter().rect_filled(rect, 6.0, pal.control);
                        }
                        ui.painter().galley(rect.center() - g.size() / 2.0, g, pal.text);
                        if r.on_hover_text("Tipo, tamaño, fecha, contenido… (Ctrl+Mayús+F)").clicked() {
                            actions.push(Action::AdvancedSearch);
                        }
                        ui.add_space(8.0);
                        let t = &self.tabs[self.active];
                        if let Some(note) = &t.search_note {
                            ui.label(RichText::new(note).font(body(11.0)).color(pal.red));
                            return;
                        }
                        if t.loading && t.filter.contains(':') && crate::core::query::get_filter(&t.filter, "contiene").is_some() {
                            ui.label(RichText::new("Leyendo archivos…").font(body(11.0)).color(pal.text3));
                            return;
                        }
                        let txt = match &t.mode {
                            Mode::Search { everywhere: false, .. } if t.in_archive => "Dentro del comprimido",
                            Mode::Search { indexed: true, .. } => "Índice",
                            Mode::Search { indexed: false, .. } if t.loading => "Recorriendo el disco…",
                            Mode::Search { indexed: false, .. } => "Recorrido del disco",
                            _ if self.settings.scope != Scope::ThisFolder && !self.covered() => "Pulsa Intro para buscar",
                            _ => "",
                        };
                        ui.label(RichText::new(txt).font(body(11.0)).color(pal.text3));
                    });
                });
                if filters {
                    let row2 = Rect::from_min_max(pos2(full.left(), full.top() + 32.0), full.max);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(row2).layout(Layout::left_to_right(Align::Center)), |ui| {
                        self.filter_row(ui, actions);
                    });
                }
            });
    }

    /// Fila de filtros de la búsqueda avanzada. Cada control escribe su `clave:valor` en el texto
    /// de búsqueda: lo que se ve en el cuadro es siempre la búsqueda completa.
    fn filter_row(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        use crate::core::query::get_filter;
        let pal = self.pal.clone();
        let q = self.tabs[self.active].filter.clone();
        ui.spacing_mut().item_spacing.x = 6.0;

        let year = chrono::Datelike::year(&chrono::Local::now());
        let kinds: &[(&str, &str)] = &[
            ("carpeta", "Carpetas"),
            ("archivo", "Archivos"),
            ("imagen", "Imágenes"),
            ("video", "Vídeos"),
            ("audio", "Audio"),
            ("documento", "Documentos"),
            ("pdf", "PDF"),
            ("hoja", "Hojas de cálculo"),
            ("presentacion", "Presentaciones"),
            ("texto", "Texto"),
            ("codigo", "Código"),
            ("comprimido", "Comprimidos"),
            ("programa", "Programas"),
            ("fuente", "Fuentes"),
            ("3d", "Modelos 3D"),
        ];
        let sizes: &[(&str, &str)] = &[
            ("vacío", "Vacío (0 bytes)"),
            ("diminuto", "Diminuto (< 16 KB)"),
            ("pequeño", "Pequeño (< 1 MB)"),
            ("mediano", "Mediano (1–128 MB)"),
            ("grande", "Grande (128 MB–1 GB)"),
            ("enorme", "Enorme (1–4 GB)"),
            ("gigante", "Gigante (> 4 GB)"),
            (">100mb", "Más de 100 MB"),
            (">1gb", "Más de 1 GB"),
        ];
        let (this_year, last_year, older) = (year.to_string(), (year - 1).to_string(), format!("<{}", year - 1));
        let older_label = format!("Antes de {}", year - 1);
        let this_label = format!("Este año ({year})");
        let last_label = format!("El año pasado ({})", year - 1);
        let dates: Vec<(&str, &str)> = vec![
            ("hoy", "Hoy"),
            ("ayer", "Ayer"),
            ("7d", "Últimos 7 días"),
            ("30d", "Últimos 30 días"),
            ("3m", "Últimos 3 meses"),
            ("1a", "Último año"),
            (&this_year, &this_label),
            (&last_year, &last_label),
            (&older, &older_label),
        ];
        let menus: [(&'static str, &str, &str, &[(&str, &str)]); 3] =
            [("tipo", "Tipo", "Cualquier tipo", kinds), ("tamaño", "Tamaño", "Cualquier tamaño", sizes), ("fecha", "Modificado", "Cualquier fecha", &dates)];
        for (key, title, any, options) in menus {
            let cur = get_filter(&q, key);
            let label = match &cur {
                None => format!("{title} ▾"),
                Some(v) => {
                    let f = crate::core::query::fold(v);
                    let name = options.iter().find(|(o, _)| crate::core::query::fold(o) == f).map_or(v.as_str(), |(_, l)| l);
                    format!("{title}: {name} ▾")
                }
            };
            let r = filter_chip(ui, &pal, &label, cur.is_some());
            egui::Popup::menu(&r).show(|ui| {
                ui.set_min_width(200.0);
                if menu_check(ui, cur.is_none(), any, "") {
                    actions.push(Action::SetFilter(key, String::new()));
                }
                ui.separator();
                for (v, l) in options {
                    let on = cur.as_deref().is_some_and(|c| crate::core::query::fold(c) == crate::core::query::fold(v));
                    if menu_check(ui, on, l, "") {
                        actions.push(Action::SetFilter(key, v.to_string()));
                    }
                }
            });
        }

        // Campos de texto: «Contiene» (dentro del archivo) y «Ruta». Se encogen si falta sitio.
        let room = (ui.available_width() - 170.0).max(120.0);
        let widths = [(room * 0.56).min(190.0), (room * 0.44).min(150.0)];
        for (k, (key, hint)) in [("contiene", "Contiene el texto…"), ("ruta", "Ruta contiene…")].into_iter().enumerate() {
            let id = Id::unique(("filtro", key));
            let focused = ui.memory(|m| m.has_focus(id));
            if !focused {
                self.adv_text[k] = get_filter(&q, key).unwrap_or_default();
            }
            let set = !self.adv_text[k].is_empty();
            let (rect, _) = ui.allocate_exact_size(vec2(widths[k], 22.0), Sense::hover());
            ui.painter().rect(
                rect,
                6.0,
                if set { pal.accent.gamma_multiply(0.15) } else { pal.field },
                Stroke::new(1.0, if focused { pal.accent } else { pal.sep }),
                egui::StrokeKind::Inside,
            );
            let inner = rect.shrink2(vec2(7.0, 3.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
            let r = child.add(
                egui::TextEdit::singleline(&mut self.adv_text[k])
                    .id(id)
                    .frame(egui::Frame::NONE)
                    .margin(Margin::ZERO)
                    .font(body(12.0))
                    .hint_text(RichText::new(hint).color(pal.text3))
                    .desired_width(inner.width()),
            );
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if enter || (r.lost_focus() && get_filter(&q, key).unwrap_or_default() != self.adv_text[k]) {
                actions.push(Action::SetFilter(key, self.adv_text[k].trim().to_string()));
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let help = filter_chip(ui, &pal, "?", false).on_hover_text("Cómo escribir búsquedas");
            egui::Popup::menu(&help).show(|ui| {
                ui.set_max_width(380.0);
                ui.label(RichText::new("Se puede escribir todo en el cuadro de búsqueda:").font(semibold(12.0)));
                for (ex, what) in [
                    ("factura 2024", "las dos palabras en el nombre"),
                    ("\"informe final\"", "la frase exacta"),
                    ("foto|imagen", "cualquiera de las dos"),
                    ("*.pdf   foto??.jpg", "comodines sobre el nombre entero"),
                    ("-borrador", "sin esa palabra"),
                    ("ext:jpg,png", "por extensión"),
                    ("tipo:video", "imagen, audio, documento, código, carpeta…"),
                    ("tamaño:>100mb", "también <1mb, 1mb..10mb, grande"),
                    ("fecha:semana", "hoy, ayer, 7d, 3m, 2024, 2024-05, >2024-01-15"),
                    ("ruta:proyectos", "en cualquier parte de la ruta"),
                    ("contiene:\"hola mundo\"", "dentro del archivo (texto y Office)"),
                    ("re:^IMG_\\d{4}", "expresión regular sobre el nombre"),
                ] {
                    ui.horizontal(|ui| {
                        ui.add_sized([150.0, 18.0], egui::Label::new(RichText::new(ex).monospace().color(pal.accent)));
                        ui.label(RichText::new(what).font(body(12.0)).color(pal.text2));
                    });
                }
            });
            let can_save = !q.trim().is_empty();
            let r = ui.add_enabled(can_save, egui::Button::new(RichText::new("Guardar búsqueda").font(body(12.0))).corner_radius(6.0));
            if r.on_hover_text("Añadirla a la barra lateral").clicked() {
                actions.push(Action::SaveSearch);
            }
        });
    }

    // --- Abajo: barra de ruta y de estado ---

    fn status_bar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let h = if self.settings.path_bar { 50.0 } else { 26.0 };
        egui::Panel::bottom("estado")
            .exact_size(h)
            .show_separator_line(true)
            .frame(egui::Frame::new().fill(pal.bg).inner_margin(Margin::symmetric(12, 0)))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                if self.settings.path_bar {
                    ui.allocate_ui_with_layout(vec2(ui.available_width(), 25.0), Layout::left_to_right(Align::Center), |ui| {
                        self.path_bar(ui, actions);
                    });
                    let y = ui.cursor().top();
                    ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, pal.sep));
                }
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 24.0), Layout::left_to_right(Align::Center), |ui| {
                    let full = ui.max_rect();
                    let t = &self.tabs[self.active];
                    // En el centro, como el Finder: "12 elementos, 62,8 GB disponibles".
                    let n = t.view.len();
                    let mut s = if !t.selected.is_empty() {
                        let (size, dirs) = t.selected_size();
                        let mut s = format!("{} de {} seleccionados", format::group_thousands(t.selected.len() as u64), format::group_thousands(n as u64));
                        if size > 0 || dirs == 0 {
                            s.push_str(&format!(" · {}", format::size_human(size)));
                        }
                        s
                    } else if t.mode == Mode::Computer {
                        format::count(self.drives.len() as u64, "unidad", "unidades")
                    } else if t.mode == Mode::Trash {
                        format::count(n as u64, "elemento en la Papelera", "elementos en la Papelera")
                    } else if t.is_search() && t.loading {
                        format!("Buscando… {} por ahora", format::count(n as u64, "encontrado", "encontrados"))
                    } else if t.is_search() {
                        format::count(n as u64, "resultado", "resultados")
                    } else {
                        format::count(n as u64, "elemento", "elementos")
                    };
                    let ops = self.ops.active();
                    if ops > 0 {
                        s.push_str(&format!(" · {}", format::count(ops as u64, "operación", "operaciones")));
                    }
                    if self.phone.server.is_some() {
                        s.push_str(" · recibiendo del teléfono");
                    }
                    if t.in_archive {
                        let arch = crate::archive::split(&t.path).map(|(a, _)| a);
                        let editable = arch.as_ref().is_some_and(|a| crate::archive::edit::editable(a));
                        let vault = arch.as_ref().is_some_and(|a| crate::archive::is_vault(a));
                        s.push_str(if vault { " · bóveda cifrada (AES-256)" } else if editable { " · dentro de un comprimido" } else { " · comprimido, solo lectura" });
                    } else if !t.is_search()
                        && let Some(d) = self.drives.iter().find(|d| t.path.starts_with(&d.root))
                    {
                        s.push_str(&format!(", {} disponibles", format::size_human(d.free)));
                    }
                    if let Some(d) = t.took
                        && matches!(t.mode, Mode::Search { .. } | Mode::Tag(_))
                    {
                        s.push_str(&format!(" · {}", format::duration(d)));
                    }
                    // A la derecha: el índice de búsqueda, corto (el detalle, al pasar el ratón).
                    let mut right_w = 0.0;
                    if let Some(svc) = &self.index {
                        let mut parts = Vec::new();
                        let mut building = Vec::new();
                        for sl in &svc.slots {
                            let root = sl.root.display().to_string();
                            let root = root.trim_end_matches('\\').to_string();
                            let progress = sl.progress.load(std::sync::atomic::Ordering::Relaxed);
                            if sl.waiting.load(std::sync::atomic::Ordering::Relaxed) {
                                continue;
                            }
                            match sl.state() {
                                State::Building => {
                                    building.push(root.clone());
                                    parts.push(format!("{root} indexando ({} elementos)", format::group_thousands(progress as u64)));
                                }
                                State::Failed => parts.push(format!("{root} sin índice")),
                                State::Ready => parts.push(format!(
                                    "{root} {} elementos{}",
                                    format::group_thousands(sl.entries() as u64),
                                    if sl.is_asleep() { " (en reposo: se carga al buscar)" } else { "" }
                                )),
                            }
                        }
                        if !parts.is_empty() {
                            let txt = if building.is_empty() { "Índice al día".to_string() } else { format!("Indexando {}…", building.join(" ")) };
                            let g = ui.painter().layout_no_wrap(txt, body(11.0), pal.text3);
                            right_w = g.size().x + 12.0;
                            let rect = Rect::from_min_size(pos2(full.right() - g.size().x, full.center().y - g.size().y / 2.0), g.size());
                            ui.painter().galley(rect.min, g, pal.text3);
                            ui.interact(rect, Id::unique("indice"), Sense::hover())
                                .on_hover_text(format!("Nombres de archivo en memoria para buscar al instante. Se mantiene al día solo.\n{}", parts.join("\n")));
                        }
                    }

                    // Deslizador del tamaño de los iconos, como el del Finder.
                    if t.view_mode == ViewMode::Icons {
                        let sw = 110.0;
                        let r = Rect::from_min_size(pos2(full.right() - right_w - sw - 34.0, full.center().y - 9.0), vec2(sw + 34.0, 18.0));
                        let small = pos2(r.left() + 6.0, r.center().y);
                        let large = pos2(r.right() - 7.0, r.center().y);
                        let track = Rect::from_min_max(pos2(r.left() + 16.0, r.center().y - 1.5), pos2(r.right() - 18.0, r.center().y + 1.5));
                        ui.painter().rect_filled(Rect::from_center_size(small, vec2(7.0, 7.0)), 1.5, pal.text3);
                        ui.painter().rect_filled(Rect::from_center_size(large, vec2(12.0, 12.0)), 2.5, pal.text3);
                        ui.painter().rect_filled(track, 2.0, pal.control_hover);
                        // Escala logarítmica: los tamaños chicos tienen el mismo recorrido que los grandes.
                        let frac = |px: f32| (px / ICON_MIN).ln() / (ICON_MAX / ICON_MIN).ln();
                        let knob_x = track.left() + track.width() * frac(self.settings.icon_px).clamp(0.0, 1.0);
                        let sr = ui.interact(track.expand2(vec2(6.0, 7.0)), Id::unique("tamaño-iconos"), Sense::click_and_drag());
                        if (sr.dragged() || sr.clicked())
                            && let Some(p) = sr.interact_pointer_pos()
                        {
                            let f = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
                            self.settings.icon_px = (ICON_MIN * (ICON_MAX / ICON_MIN).powf(f)).round();
                        }
                        if sr.drag_stopped() || sr.clicked() {
                            self.settings.save();
                        }
                        ui.painter().circle_filled(pos2(knob_x, track.center().y), 6.5, if sr.hovered() || sr.dragged() { pal.text } else { pal.text2 });
                        sr.on_hover_text(format!("Tamaño de los iconos: {} px (también Ctrl + rueda)", self.settings.icon_px.round()));
                        right_w += sw + 44.0;
                    }
                    let t = &self.tabs[self.active];

                    // A la izquierda: avisos y lo que está en marcha.
                    let mut left = full.left();
                    if t.loading {
                        ui.add(egui::Spinner::new().size(12.0).color(pal.text3));
                        ui.add_space(4.0);
                        left = ui.cursor().left();
                    }
                    let mut msg: Option<(String, bool)> = t.error.clone().map(|e| (e, true));
                    if let Some((m, err, at)) = &self.status {
                        if at.elapsed() < Duration::from_secs(6) {
                            msg = Some((m.clone(), *err));
                        } else {
                            self.status = None;
                        }
                    }
                    // En el centro, como el Finder; si hay un aviso, el resumen va justo detrás.
                    let center_g = ui.painter().layout_no_wrap(s, body(11.5), pal.text2);
                    let mut cx = full.center().x - center_g.size().x / 2.0;
                    if let Some((m, err)) = msg {
                        let g = galley_trunc(ui.painter(), &m, body(11.5), if err { pal.red } else { pal.accent }, (full.width() - right_w - center_g.size().x - 30.0).max(60.0));
                        let gw = g.size().x;
                        ui.painter().galley(pos2(left, full.center().y - g.size().y / 2.0), g, pal.text2);
                        cx = cx.max(left + gw + 16.0);
                    }
                    cx = cx.min(full.right() - right_w - center_g.size().x).max(left);
                    ui.painter().galley(pos2(cx, full.center().y - center_g.size().y / 2.0), center_g, pal.text2);
                });
            });
    }

    /// La ruta de la carpeta (o del elemento elegido en una búsqueda), con iconos: clic en una
    /// carpeta para ir a ella.
    fn path_bar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let pal = self.pal.clone();
        let t = &self.tabs[self.active];
        if super::places::is_place(&t.path) {
            if let Some(title) = super::places::title(&t.mode) {
                ui.label(RichText::new(title).font(body(11.5)).color(pal.text2));
            }
            return;
        }
        let mut last_file: Option<String> = None;
        let path = if t.is_search() {
            match t.cursor.filter(|c| t.selected.contains(c)) {
                Some(c) => {
                    let e = &t.items[c as usize].entry;
                    if !e.is_dir() {
                        last_file = Some(e.ext());
                    }
                    t.item_path(c)
                }
                None => {
                    if t.tag().is_some() {
                        return;
                    }
                    t.path.clone()
                }
            }
        } else {
            t.path.clone()
        };
        let in_archive = t.in_archive;
        let crumbs = crumbs(&path);
        let avail = ui.available_width();
        // Si no cabe, se ven las últimas carpetas.
        let mut used = 0.0;
        let mut start = crumbs.len();
        while start > 0 {
            let w = crumbs[start - 1].0.chars().count() as f32 * 6.5 + 40.0;
            if used + w > avail - 30.0 && start < crumbs.len() {
                break;
            }
            used += w;
            start -= 1;
        }
        if start > 0 {
            ui.label(RichText::new("…").color(pal.text3));
        }
        for (k, (label, p)) in crumbs.iter().enumerate().skip(start) {
            if k > start || start > 0 {
                let (r, _) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::hover());
                let c = r.center();
                ui.painter().line(vec![c + vec2(-1.5, -3.5), c + vec2(2.0, 0.0), c + vec2(-1.5, 3.5)], Stroke::new(1.2, pal.text3));
            }
            let key = match (&last_file, k) {
                (_, 0) => IconKey::Path(p.clone()),
                // El comprimido en el que estamos: su icono, no el de carpeta.
                _ if in_archive && crate::archive::is_archive_path(p) => {
                    IconKey::Ext(p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default())
                }
                (Some(ext), k) if k + 1 == crumbs.len() => IconKey::Ext(ext.clone()),
                _ => IconKey::Folder,
            };
            let tex = self.icon(&key);
            let g = ui.painter().layout_no_wrap(label.clone(), body(11.5), pal.text2);
            let (rect, r) = ui.allocate_exact_size(vec2(g.size().x + 26.0, 20.0), Sense::click());
            if !(last_file.is_some() && k + 1 == crumbs.len()) {
                super::dnd::folder(ui, rect, p.clone());
            }
            if r.hovered() {
                ui.painter().rect_filled(rect, 4.0, pal.control);
            }
            if let Some(tex) = tex {
                ui.painter().image(tex, Rect::from_center_size(pos2(rect.left() + 10.0, rect.center().y), vec2(14.0, 14.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            ui.painter().galley(pos2(rect.left() + 21.0, rect.center().y - g.size().y / 2.0), g, pal.text2);
            if r.clicked() && *p != path {
                actions.push(Action::Navigate(p.clone()));
            } else if r.double_clicked() {
                actions.push(Action::OpenPath(p.clone()));
            }
        }
    }

    // --- Vista de lista ---

    pub(super) fn file_list(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let tab_id = self.tabs[self.active].id;
        let bg = ui.interact(full, Id::unique(("fondo", self.tabs[self.active].id)), Sense::click());
        let modifiers = ui.input(|i| i.modifiers);
        let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
        let search = self.tabs[self.active].is_search();
        let pal = self.pal.clone();
        let folder_bg = self.folder_bg;

        let mut clicked: Option<(u32, bool)> = None;
        let mut double: Option<u32> = None;
        let mut sort_by: Option<SortCol> = None;
        let mut commit_rename = false;
        let mut cancel_rename = false;
        let mut ctx_actions: Vec<Action> = Vec::new();

        // Columnas: nombre (lo que sobra), [carpeta], fecha, tamaño, clase.
        let [mut w_date, mut w_size, mut w_kind, mut w_folder] = self.settings.col_widths;
        let fixed = w_date + w_size + w_kind + if search { w_folder } else { 0.0 };
        // Si no cabe todo (panel de vista previa, vista doble), las columnas fijas se estrechan
        // a la vez para que el nombre conserve al menos 200 puntos; los anchos guardados no cambian.
        let avail = full.width() - 16.0;
        let scale = ((avail - 200.0) / fixed).clamp(0.45, 1.0);
        let (d_date, d_size, d_kind, d_folder) = ((w_date * scale).max(84.0), (w_size * scale).max(58.0), (w_kind * scale).max(60.0), (w_folder * scale).max(90.0));
        let d_fixed = d_date + d_size + d_kind + if search { d_folder } else { 0.0 };
        let w_name = (avail - d_fixed).max(160.0);
        let mut cols: Vec<(&str, SortCol, f32, bool)> = vec![("Nombre", SortCol::Name, w_name, false)];
        if search {
            cols.push(("Carpeta", SortCol::Folder, d_folder, false));
        }
        cols.push(("Fecha de modificación", SortCol::Modified, d_date, false));
        cols.push(("Tamaño", SortCol::Size, d_size, true));
        cols.push(("Clase", SortCol::Type, d_kind, false));
        let x0 = full.left() + 8.0;
        let mut xs = Vec::new();
        let mut x = x0;
        for c in &cols {
            xs.push(x);
            x += c.2;
        }

        // Cabecera.
        let header = Rect::from_min_size(full.min, vec2(full.width(), 26.0));
        let sort = self.tabs[self.active].sort;
        for (k, (title, col, w, right)) in cols.iter().enumerate() {
            let rect = Rect::from_min_size(pos2(xs[k], header.top()), vec2(*w, header.height()));
            let r = ui.interact(rect, Id::unique(("cabecera", tab_id, k)), Sense::click());
            let active = sort.0 == *col;
            let color = if active { pal.text } else { pal.text2 };
            let font = if active { semibold(11.5) } else { body(11.5) };
            let g = galley_trunc(ui.painter(), title, font, color, w - 26.0);
            let tx = if *right { rect.right() - 10.0 - g.size().x - if active { 14.0 } else { 0.0 } } else { rect.left() + 8.0 };
            let gw = g.size().x;
            ui.painter().galley(pos2(tx, rect.center().y - g.size().y / 2.0), g, color);
            if active {
                let c = pos2(if *right { rect.right() - 14.0 } else { tx + gw + 10.0 }, rect.center().y);
                let s = Stroke::new(1.3, pal.text2);
                if sort.1 {
                    ui.painter().line(vec![c + vec2(-3.5, 2.0), c + vec2(0.0, -1.5), c + vec2(3.5, 2.0)], s);
                } else {
                    ui.painter().line(vec![c + vec2(-3.5, -1.5), c + vec2(0.0, 2.0), c + vec2(3.5, -1.5)], s);
                }
            }
            if k > 0 {
                ui.painter().vline(rect.left(), rect.top() + 6.0..=rect.bottom() - 6.0, Stroke::new(1.0, pal.sep));
            }
            if r.clicked() {
                sort_by = Some(*col);
            }
            // El borde derecho de cada columna fija se arrastra para cambiar su ancho.
            if k > 0 {
                let handle = Rect::from_center_size(pos2(rect.left(), rect.center().y), vec2(8.0, rect.height()));
                let hr = ui.interact(handle, Id::unique(("ancho", tab_id, k)), Sense::drag());
                if hr.hovered() || hr.dragged() {
                    ui.ctx().set_cursor_icon(CursorIcon::ResizeColumn);
                }
                if hr.dragged() {
                    let dx = -hr.drag_delta().x;
                    let target = match col {
                        SortCol::Folder => &mut w_folder,
                        SortCol::Modified => &mut w_date,
                        SortCol::Size => &mut w_size,
                        _ => &mut w_kind,
                    };
                    *target = (*target + dx).clamp(60.0, 500.0);
                }
                if hr.drag_stopped() {
                    self.settings.save();
                }
            }
        }
        self.settings.col_widths = [w_date, w_size, w_kind, w_folder];
        ui.painter().hline(full.x_range(), header.bottom(), Stroke::new(1.0, pal.sep));

        let ExplorerApp { tabs, active, icon_cache, icons, type_names, cut, rename, tags, settings, pv, compare, .. } = self;
        let marks = compare.as_ref().and_then(|c| c.marks.get(&tab_id));
        let mut hovered_video: Option<PathBuf> = None;
        let t = &mut tabs[*active];
        let body_rect = Rect::from_min_max(pos2(full.left(), header.bottom() + 1.0), full.max);
        let total = t.view.len();
        let mut area = egui::ScrollArea::vertical().id_salt(("lista", t.id, search)).auto_shrink(false);
        if let Some(row) = t.scroll_to.take() {
            let y0 = row as f32 * ROW_H;
            let off = if y0 < t.scroll_off { y0 } else if y0 + ROW_H > t.scroll_off + t.view_h { y0 + ROW_H - t.view_h } else { t.scroll_off };
            area = area.vertical_scroll_offset(off.max(0.0));
        }
        let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body_rect));
        body_ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let out = area.show_rows(&mut body_ui, ROW_H, total.max(1), |ui, range| {
            let top = ui.max_rect().top();
            let start = range.start;
            for r in range {
                if r >= total {
                    break;
                }
                let i = t.view[r];
                let rect = Rect::from_min_size(pos2(full.left(), top + (r - start) as f32 * ROW_H), vec2(full.width(), ROW_H));
                let it = &t.items[i as usize];
                let e = &it.entry;
                let full_path = t.item_path(i);
                let parent_dir: &Path = it.parent.as_deref().unwrap_or(&t.path);
                let ext = e.ext();
                let selected = t.selected.contains(&i);
                let dim = e.is_hidden() || cut.contains(&full_path);
                let resp = ui.interact(rect, Id::unique(("fila", t.id, i)), Sense::click_and_drag());
                if e.is_dir() {
                    super::dnd::folder(ui, rect, full_path.clone());
                }
                let mut name_r = Rect::NOTHING;

                // Fondo: rayas alternas y selección redondeada.
                if r % 2 == 1 && !folder_bg {
                    ui.painter().rect_filled(rect, 0.0, pal.stripe);
                }
                let (sel_bg, sel_fg) = ctx_dark_selection(focused, &pal);
                if selected && pal.style == UiStyle::Mac {
                    let mut sr = rect.shrink2(vec2(6.0, 0.0));
                    // Selecciones seguidas se juntan en un solo bloque, como en el Finder.
                    let prev = r > 0 && t.selected.contains(&t.view[r - 1]);
                    let next = r + 1 < total && t.selected.contains(&t.view[r + 1]);
                    let k = pal.r(5.0).round() as u8;
                    let cr = CornerRadius { nw: if prev { 0 } else { k }, ne: if prev { 0 } else { k }, sw: if next { 0 } else { k }, se: if next { 0 } else { k } };
                    if !prev {
                        sr.min.y += 0.5;
                    }
                    pal.paint_selection(ui.painter(), sr, focused, Some(cr));
                } else if selected {
                    pal.paint_selection(ui.painter(), rect.shrink2(vec2(6.0, 1.0)), focused, None);
                } else if resp.hovered() && pal.style != UiStyle::Mac {
                    pal.paint_hover(ui.painter(), rect.shrink2(vec2(6.0, 1.0)), pal.control);
                }
                let fg = if selected { sel_fg } else if dim { pal.text3 } else { pal.text };
                let fg2 = if selected { sel_fg } else { pal.text2 };

                // Nombre con icono y etiquetas.
                let key = IconKey::for_entry(parent_dir, &e.name, e.is_dir(), &ext);
                let name_x = xs[0] + 6.0;
                if let Some(tex) = icon_lookup(icon_cache, icons, key, IconSize::Small, None) {
                    let ir = Rect::from_center_size(pos2(name_x + ICON / 2.0, rect.center().y), vec2(ICON, ICON));
                    ui.painter().image(tex, ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), if dim { Color32::from_white_alpha(120) } else { Color32::WHITE });
                }
                let tagv = tags.get(&full_path).to_vec();
                let tag_w = if tagv.is_empty() { 0.0 } else { 8.0 + tagv.len() as f32 * 7.0 };
                let renaming_this = rename.as_ref().is_some_and(|rn| rn.tab == t.id && rn.item == i);
                let text_x = name_x + ICON + 7.0;
                if renaming_this {
                    let rn = rename.as_mut().unwrap();
                    let er = Rect::from_min_max(pos2(text_x - 3.0, rect.top() + 2.0), pos2(xs[0] + cols[0].2 - 8.0, rect.bottom() - 2.0));
                    let (c, cc) = rename_field(ui, er, rn, e.is_dir(), &pal);
                    commit_rename |= c;
                    cancel_rename |= cc;
                } else {
                    let g = galley_trunc(ui.painter(), &e.name, body(13.0), fg, cols[0].2 - ICON - 20.0 - tag_w);
                    let gw = g.size().x;
                    name_r = Rect::from_min_size(pos2(text_x, rect.top()), vec2(gw, ROW_H));
                    ui.painter().galley(pos2(text_x, rect.center().y - g.size().y / 2.0), g, fg);
                    draw_tag_dots(ui.painter(), pos2(text_x + gw + 8.0, rect.center().y), &tagv, &settings.tags, if selected { sel_bg } else { pal.bg });
                    if let Some(d) = marks.and_then(|m| m.get(&e.name.to_lowercase())) {
                        super::compare::paint_mark(ui.painter(), pos2(xs[0] + cols[0].2 - 6.0, rect.center().y), *d, &pal);
                    }
                }
                let mut k = 1;
                let cell = |k: usize| Rect::from_min_size(pos2(xs[k], rect.top()), vec2(cols[k].2, ROW_H));
                if search {
                    let c = cell(k);
                    let g = galley_trunc(ui.painter(), &parent_dir.display().to_string(), body(12.5), fg2, c.width() - 14.0);
                    ui.painter().galley(pos2(c.left() + 8.0, c.center().y - g.size().y / 2.0), g, fg2);
                    k += 1;
                }
                let c = cell(k);
                let g = galley_trunc(ui.painter(), &format::date(e.modified), body(12.5), fg2, c.width() - 14.0);
                ui.painter().galley(pos2(c.left() + 8.0, c.center().y - g.size().y / 2.0), g, fg2);
                let c = cell(k + 1);
                let size_txt = if e.is_dir() && e.size == 0 { "--".to_string() } else { format::size_human(e.size) };
                let g = galley_trunc(ui.painter(), &size_txt, body(12.5), fg2, c.width() - 14.0);
                ui.painter().galley(pos2(c.right() - 10.0 - g.size().x, c.center().y - g.size().y / 2.0), g, fg2);
                let c = cell(k + 2);
                let kind = kind_name(type_names, e.is_dir(), &ext);
                let g = galley_trunc(ui.painter(), &kind, body(12.5), fg2, c.width() - 14.0);
                ui.painter().galley(pos2(c.left() + 8.0, c.center().y - g.size().y / 2.0), g, fg2);

                // Fotos y vídeos: miniatura al pasar el ratón (el vídeo, moviéndose).
                let video = !e.is_dir() && crate::win::preview::is_video(&ext);
                let resp = if !e.is_dir() && has_thumbnail(&ext) && rename.is_none() {
                    if video && resp.hovered() {
                        hovered_video = Some(full_path.clone());
                    }
                    let thumb = icon_cache.get(&(IconKey::Thumb(full_path.clone()), IconSize::Large)).and_then(|h| h.clone());
                    let frame = pv.get(&crate::win::preview::Slot::Hover).filter(|st| st.path == full_path).and_then(|st| super::panels::hover_frame(st).map(|(t, f)| (t.clone(), f)));
                    if resp.hovered() && thumb.is_none() && frame.is_none() {
                        let _ = icon_lookup(icon_cache, icons, IconKey::Thumb(full_path.clone()), IconSize::Large, None);
                    }
                    if thumb.is_some() || frame.is_some() {
                        resp.on_hover_ui(|ui| {
                            let (tex, frac) = match &frame {
                                Some((t, f)) => (t.clone(), Some(*f)),
                                None => (thumb.clone().unwrap(), None),
                            };
                            let sz = tex.resolution_vec2();
                            let scale = (240.0 / sz.x.max(sz.y)).min(if frac.is_some() { 1.0 } else { 2.0 });
                            let (r, _) = ui.allocate_exact_size(sz * scale, Sense::hover());
                            ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                            if let Some(f) = frac {
                                ui.painter().rect_filled(Rect::from_min_size(pos2(r.left(), r.bottom() - 3.0), vec2(r.width() * f, 3.0)), 0.0, pal.accent);
                            }
                        })
                    } else {
                        resp
                    }
                } else {
                    resp
                };
                if resp.clicked() {
                    clicked = Some((i, false));
                    if slow_click_on(&resp, name_r, selected, t.selected.len(), modifiers) {
                        ctx_actions.push(Action::SlowClick(i));
                    }
                }
                if resp.secondary_clicked() {
                    clicked = Some((i, true));
                }
                if resp.double_clicked() {
                    double = Some(i);
                }
                if resp.drag_started_by(PointerButton::Primary) {
                    ctx_actions.push(Action::DragOut(i));
                }
                if resp.secondary_clicked() && modifiers.shift {
                    // Mayús+clic derecho: directamente el menú completo de Windows.
                    ctx_actions.push(Action::ShellMenu(Vec::new()));
                } else if !modifiers.shift {
                    resp.context_menu(|ui| {
                        item_menu(ui, &full_path, e.is_dir(), search, &settings.tags, &[], &mut ctx_actions);
                    });
                }
            }
        });
        t.scroll_off = out.state.clamped_offset().y;
        t.view_h = out.inner_rect.height();

        self.update_hover(hovered_video);
        let (rename_done, rename_cancel) = (commit_rename, cancel_rename);
        let _ = ctx;
        self.after_view(bg, clicked, double, sort_by, modifiers, search, ctx_actions, rename_done, rename_cancel, full, actions);
    }

    /// Lo común a las dos vistas tras dibujar: clics, doble clic, orden, mensaje de vacío y
    /// menú del fondo.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn after_view(
        &mut self,
        bg: egui::Response,
        clicked: Option<(u32, bool)>,
        double: Option<u32>,
        sort_by: Option<SortCol>,
        modifiers: Modifiers,
        search: bool,
        mut ctx_actions: Vec<Action>,
        commit_rename: bool,
        cancel_rename: bool,
        full: Rect,
        actions: &mut Vec<Action>,
    ) {
        let pal = self.pal.clone();
        let ctx = bg.ctx.clone();
        if clicked.is_some() || double.is_some() || bg.clicked() || bg.secondary_clicked() {
            self.rename_click = None;
        }
        let t = &mut self.tabs[self.active];
        if let Some((i, secondary)) = clicked
            && !(secondary && t.selected.contains(&i))
        {
            t.click(i, modifiers.command && !secondary, modifiers.shift && !secondary);
        }
        if let Some(i) = double {
            let p = t.item_path(i);
            let is_dir = t.items[i as usize].entry.is_dir();
            if search && is_dir {
                ctx_actions.push(Action::Navigate(p));
            } else {
                t.selected.clear();
                t.selected.insert(i);
                ctx_actions.push(Action::OpenSelected);
            }
        }
        if let Some(c) = sort_by {
            t.set_sort(c);
        }
        if t.view.is_empty() && !t.loading {
            let msg = if t.error.is_some() {
                ""
            } else if t.tag().is_some() {
                "Ningún archivo tiene esta etiqueta."
            } else if t.is_search() {
                "Sin resultados"
            } else if !t.filter.is_empty() {
                "Ningún elemento coincide con el filtro."
            } else if crate::win::network::server_of(&t.path).is_some() {
                "Este equipo no comparte carpetas (o pide iniciar sesión)"
            } else {
                "Carpeta vacía"
            };
            bg.ctx.layer_painter(bg.layer_id).text(full.center() - vec2(0.0, 30.0), Align2::CENTER_CENTER, msg, body(15.0), pal.text3);
        }
        let here = t.path.clone();
        if bg.clicked() && clicked.is_none() && double.is_none() {
            t.selected.clear();
        }
        // Los elementos se reparten el menú por fila; el fondo tiene el suyo.
        if bg.secondary_clicked() && clicked.is_none() {
            t.selected.clear();
        }
        bg.context_menu(|ui| {
            if !search {
                if ui.button("Nueva carpeta").clicked() {
                    ctx_actions.push(Action::NewFolder);
                    ui.close();
                }
                if ui.add_enabled(crate::win::clipboard::has_files(), egui::Button::new("Pegar")).clicked() {
                    ctx_actions.push(Action::Paste(here.clone()));
                    ui.close();
                }
                ui.separator();
            }
            ui.menu_button("Ver", |ui| {
                if ui.button("Como iconos").clicked() {
                    ctx_actions.push(Action::SetView(ViewMode::Icons));
                    ui.close();
                }
                if ui.button("Como lista").clicked() {
                    ctx_actions.push(Action::SetView(ViewMode::List));
                    ui.close();
                }
                if ui.button("Como columnas").clicked() {
                    ctx_actions.push(Action::SetView(ViewMode::Columns));
                    ui.close();
                }
                if ui.button("Como galería").clicked() {
                    ctx_actions.push(Action::SetView(ViewMode::Gallery));
                    ui.close();
                }
            });
            if ui.button("Calcular tamaños de carpetas").clicked() {
                ctx_actions.push(Action::FolderSizes);
                ui.close();
            }
            if ui.button("Actualizar").clicked() {
                ctx_actions.push(Action::Refresh);
                ui.close();
            }
            ui.separator();
            if ui.button("Abrir terminal aquí").clicked() {
                ctx_actions.push(Action::Terminal(here.clone()));
                ui.close();
            }
            if ui.button("Copiar ruta de la carpeta").clicked() {
                ctx.copy_text(here.display().to_string());
                ui.close();
            }
            if ui.button("Abrir en el Explorador de Windows").clicked() {
                let _ = std::process::Command::new("explorer.exe").arg(&here).spawn();
                ui.close();
            }
            if ui.button("Añadir a Favoritos").clicked() {
                ctx_actions.push(Action::Pin(here.clone()));
                ui.close();
            }
            if ui.button("Más opciones de Windows…").clicked() {
                ctx_actions.push(Action::ShellMenu(vec![here.clone()]));
                ui.close();
            }
            ui.separator();
            if ui.button("Propiedades").clicked() {
                ctx_actions.push(Action::Properties(here.clone()));
                ui.close();
            }
        });

        if commit_rename {
            self.commit_rename();
        } else if cancel_rename {
            self.rename = None;
        }
        actions.extend(ctx_actions);
    }

    // --- Vista de iconos ---

    pub(super) fn file_grid(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let full = ui.max_rect();
        let bg = ui.interact(full, Id::unique(("fondo", self.tabs[self.active].id)), Sense::click());
        let modifiers = ui.input(|i| i.modifiers);
        let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
        let search = self.tabs[self.active].is_search();
        let pal = self.pal.clone();

        let mut clicked: Option<(u32, bool)> = None;
        let mut double: Option<u32> = None;
        let mut commit_rename = false;
        let mut cancel_rename = false;
        let mut ctx_actions: Vec<Action> = Vec::new();

        // Ctrl+rueda sobre la vista: iconos más grandes o más chicos, como en Windows.
        let zoom = ui.input(|i| if i.pointer.hover_pos().is_some_and(|p| full.contains(p)) { i.zoom_delta() } else { 1.0 });
        if zoom != 1.0 {
            let s = (self.settings.icon_px * zoom.powf(1.6)).clamp(ICON_MIN, ICON_MAX);
            if (s - self.settings.icon_px).abs() > 0.01 {
                self.settings.icon_px = s;
                self.icon_px_dirty = true;
            }
        }
        if self.icon_px_dirty && !ui.input(|i| i.modifiers.command) {
            self.icon_px_dirty = false;
            self.settings.save();
        }
        let big = self.settings.icon_px.round();
        let (min_w, cell_h, inline) = cell_metrics(big);
        let inner_w = full.width() - 24.0;
        let cols = ((inner_w / min_w).floor() as usize).max(1);
        self.grid_cols = cols;
        // Las celdas se reparten el ancho, como en el Finder.
        let cell_w = inner_w / cols as f32;

        let ExplorerApp { tabs, active, icon_cache, icons, cut, rename, tags, settings, pv, compare, .. } = self;
        let marks = compare.as_ref().and_then(|c| c.marks.get(&tabs[*active].id));
        let mut hovered_video: Option<PathBuf> = None;
        let t = &mut tabs[*active];
        let total = t.view.len();
        let rows = total.div_ceil(cols);
        let mut area = egui::ScrollArea::vertical().id_salt(("iconos", t.id, search)).auto_shrink(false);
        if let Some(item_row) = t.scroll_to.take() {
            let row = item_row / cols;
            let y0 = 10.0 + row as f32 * cell_h;
            let off = if y0 < t.scroll_off { y0 - 10.0 } else if y0 + cell_h > t.scroll_off + t.view_h { y0 + cell_h - t.view_h + 10.0 } else { t.scroll_off };
            area = area.vertical_scroll_offset(off.max(0.0));
        }
        let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(full));
        body_ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let out = area.show_rows(&mut body_ui, cell_h, rows.max(1) + 1, |ui, range| {
            let start = range.start;
            let origin = ui.max_rect().min + vec2(12.0, 10.0) - vec2(0.0, start as f32 * cell_h);
            for row in range {
                for col in 0..cols {
                    let r = row * cols + col;
                    if r >= total {
                        break;
                    }
                    let i = t.view[r];
                    let cell = Rect::from_min_size(origin + vec2(col as f32 * cell_w, row as f32 * cell_h), vec2(cell_w, cell_h));
                    let it = &t.items[i as usize];
                    let e = &it.entry;
                    let full_path = t.item_path(i);
                    let parent_dir: &Path = it.parent.as_deref().unwrap_or(&t.path);
                    let ext = e.ext();
                    let selected = t.selected.contains(&i);
                    let dim = e.is_hidden() || cut.contains(&full_path);
                    let icon_rect = if inline {
                        Rect::from_center_size(pos2(cell.left() + 6.0 + big / 2.0, cell.center().y), vec2(big, big))
                    } else {
                        Rect::from_center_size(pos2(cell.center().x, cell.top() + 8.0 + big / 2.0), vec2(big, big))
                    };
                    let hw = (cell_w / 2.0 - 6.0).min(big / 2.0 + 30.0);
                    let hit = if inline { cell.shrink2(vec2(2.0, 1.0)) } else { Rect::from_min_max(pos2(cell.center().x - hw, cell.top() + 2.0), pos2(cell.center().x + hw, cell.bottom() - 6.0)) };
                    let resp = ui.interact(hit, Id::unique(("celda", t.id, i)), Sense::click_and_drag());
                    if e.is_dir() {
                        super::dnd::folder(ui, hit, full_path.clone());
                    }
                    let mut name_r = Rect::NOTHING;

                    if selected && !inline && pal.style == UiStyle::Mac {
                        ui.painter().rect_filled(icon_rect.expand(6.0), pal.r(8.0), pal.sel_inactive.gamma_multiply(if pal.dark { 1.0 } else { 0.9 }));
                    } else if selected && !inline {
                        // WinUI y Material: todo el elemento, icono y nombre, en un bloque.
                        let (sel_bg, _) = ctx_dark_selection(focused, &pal);
                        ui.painter().rect_filled(hit, pal.r(if pal.style == UiStyle::Material { 12.0 } else { 6.0 }), sel_bg);
                        if pal.style == UiStyle::WinUi {
                            ui.painter().rect_stroke(hit, pal.r(6.0), Stroke::new(1.0, pal.accent.gamma_multiply(if focused { 0.55 } else { 0.0 })), StrokeKind::Inside);
                        }
                    } else if !inline && resp.hovered() && pal.style != UiStyle::Mac {
                        ui.painter().rect_filled(hit, pal.r(if pal.style == UiStyle::Material { 12.0 } else { 6.0 }), pal.control);
                    } else if inline && selected {
                        pal.paint_selection(ui.painter(), hit, focused, None);
                    } else if inline && resp.hovered() {
                        pal.paint_hover(ui.painter(), hit, pal.control);
                    }
                    // Texturas: la pequeña (16 px) para los iconos pequeños; si no, la grande (128 px).
                    let tex_size = if big <= 20.0 { IconSize::Small } else { IconSize::Large };
                    // Miniatura si el tipo la tiene; si no, el icono grande del tipo.
                    let thumb_key = (!e.is_dir() && has_thumbnail(&ext)).then(|| IconKey::Thumb(full_path.clone()));
                    let key = IconKey::for_entry(parent_dir, &e.name, e.is_dir(), &ext);
                    let tint = if dim { Color32::from_white_alpha(120) } else { Color32::WHITE };
                    let mut drawn = false;
                    let mut drawn_rect: Option<Rect> = None;
                    if let Some(tk) = thumb_key.filter(|_| big >= 32.0) {
                        let tex = icon_lookup(icon_cache, icons, tk.clone(), IconSize::Large, None);
                        if let (Some(tex), Some(Some(h))) = (tex, icon_cache.get(&(tk, IconSize::Large))) {
                            let sz = h.resolution_vec2();
                            let scale = big / sz.x.max(sz.y);
                            let ir = Rect::from_center_size(icon_rect.center(), sz * scale);
                            ui.painter().image(tex, ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                            ui.painter().rect_stroke(ir, 2.0, Stroke::new(1.0, pal.sep), StrokeKind::Outside);
                            drawn = true;
                            drawn_rect = Some(ir);
                        }
                    }
                    if !drawn {
                        let sample = matches!(key, IconKey::Ext(_)).then(|| full_path.clone());
                        if let Some(tex) = icon_lookup(icon_cache, icons, key.clone(), tex_size, sample) {
                            ui.painter().image(tex, icon_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                        } else if let Some(tex) = icon_lookup(icon_cache, icons, key.clone(), IconSize::Small, None) {
                            ui.painter().image(tex, Rect::from_center_size(icon_rect.center(), vec2(big.min(32.0), big.min(32.0))), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                        }
                    }
                    // El icono de la extensión, pequeño, en la esquina de abajo a la derecha.
                    if big >= 48.0 && matches!(key, IconKey::Ext(_)) && crate::win::material::active_for(&ext) {
                        let content = drawn_rect.unwrap_or_else(|| icon_rect.shrink2(vec2(big * 0.12, big * 0.04)));
                        let s = (big * 0.3).clamp(18.0, 46.0);
                        let br = Rect::from_min_size(content.right_bottom() - vec2(s * 0.8, s * 0.8), vec2(s, s));
                        if let Some(tex) = icon_lookup(icon_cache, icons, IconKey::Badge(ext.clone()), IconSize::Large, None) {
                            ui.painter().rect_filled(br.expand(1.5), s * 0.24, pal.sep);
                            ui.painter().rect_filled(br, s * 0.22, if pal.dark { Color32::from_gray(38) } else { Color32::WHITE });
                            ui.painter().image(tex, br.shrink(s * 0.1), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                        }
                    }
                    if let Some(d) = marks.and_then(|m| m.get(&e.name.to_lowercase())) {
                        let c = pos2(icon_rect.right() - 2.0, icon_rect.top() + 4.0);
                        ui.painter().circle_filled(c, 6.0, pal.bg);
                        ui.painter().circle_filled(c, 4.5, d.color(&pal));
                        let _ = ui.interact(Rect::from_center_size(c, vec2(12.0, 12.0)), Id::unique(("marca", t.id, i)), Sense::hover()).on_hover_text(d.label());
                    }
                    // Vídeo bajo el ratón: se mueve, como en YouTube.
                    if resp.hovered() && crate::win::preview::is_video(&ext) {
                        hovered_video = Some(full_path.clone());
                        if let Some(st) = pv.get(&crate::win::preview::Slot::Hover).filter(|st| st.path == full_path)
                            && let Some((tex, frac)) = super::panels::hover_frame(st)
                        {
                            let sz = tex.resolution_vec2();
                            let room = vec2(cell_w - 10.0, big + 8.0);
                            let scale = (room.x / sz.x).min(room.y / sz.y);
                            let ir = Rect::from_center_size(icon_rect.center(), sz * scale);
                            ui.painter().rect_filled(ir.expand(1.0), 3.0, Color32::BLACK);
                            ui.painter().image(tex.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                            let bar = Rect::from_min_size(pos2(ir.left(), ir.bottom() - 3.0), vec2(ir.width() * frac, 3.0));
                            ui.painter().rect_filled(bar, 0.0, pal.accent);
                        }
                    }

                    // Nombre: hasta dos líneas centradas; seleccionado, en una cápsula azul.
                    let name_top = icon_rect.bottom() + 9.0;
                    let name_w = if inline { cell_w - big - 22.0 } else { (cell_w - 12.0).max(100.0) };
                    let renaming_this = rename.as_ref().is_some_and(|rn| rn.tab == t.id && rn.item == i);
                    if renaming_this {
                        let rn = rename.as_mut().unwrap();
                        let er = if inline {
                            Rect::from_min_size(pos2(icon_rect.right() + 6.0, cell.center().y - 11.0), vec2(name_w, 22.0))
                        } else {
                            Rect::from_min_size(pos2(cell.center().x - name_w / 2.0 - 2.0, name_top - 2.0), vec2(name_w + 4.0, 22.0))
                        };
                        let (c, cc) = rename_field(ui, er, rn, e.is_dir(), &pal);
                        commit_rename |= c;
                        cancel_rename |= cc;
                    } else {
                        let (sel_bg, sel_fg) = ctx_dark_selection(focused, &pal);
                        let fg = if selected { sel_fg } else if dim { pal.text3 } else { pal.text };
                        let tagv = tags.get(&full_path).to_vec();
                        let mut job = egui::text::LayoutJob::simple(e.name.to_string(), body(12.0), fg, name_w);
                        job.wrap = egui::text::TextWrapping { max_width: name_w, max_rows: if inline { 1 } else { 2 }, break_anywhere: inline, overflow_character: Some('…') };
                        job.halign = if inline { Align::LEFT } else { Align::Center };
                        let g = ui.painter().layout_job(job);
                        let pos = if inline { pos2(icon_rect.right() + 6.0, cell.center().y - g.size().y / 2.0) } else { pos2(cell.center().x, name_top) };
                        if selected && !inline && pal.style == UiStyle::Mac {
                            for row in &g.rows {
                                let rr = row.rect().translate(pos.to_vec2()).expand2(vec2(5.0, 1.0));
                                ui.painter().rect_filled(rr, 4.0, sel_bg);
                            }
                        }
                        if !tagv.is_empty() {
                            let first = g.rows.first().map_or(Rect::NOTHING, |r| r.rect().translate(pos.to_vec2()));
                            let dots_w = tagv.len() as f32 * 7.0 + 2.0;
                            let x = if inline { first.right() + 6.0 } else { first.left() - 8.0 - dots_w };
                            draw_tag_dots(ui.painter(), pos2(x, first.center().y), &tagv, &settings.tags, pal.bg);
                        }
                        for row in &g.rows {
                            name_r = name_r.union(row.rect().translate(pos.to_vec2()));
                        }
                        ui.painter().galley(pos, g, fg);
                    }

                    if resp.clicked() {
                        clicked = Some((i, false));
                        if slow_click_on(&resp, name_r, selected, t.selected.len(), modifiers) {
                            ctx_actions.push(Action::SlowClick(i));
                        }
                    }
                    if resp.secondary_clicked() {
                        clicked = Some((i, true));
                    }
                    if resp.double_clicked() {
                        double = Some(i);
                    }
                    if resp.drag_started_by(PointerButton::Primary) {
                        ctx_actions.push(Action::DragOut(i));
                    }
                    if resp.secondary_clicked() && modifiers.shift {
                        // Mayús+clic derecho: directamente el menú completo de Windows.
                        ctx_actions.push(Action::ShellMenu(Vec::new()));
                    } else if !modifiers.shift {
                        resp.context_menu(|ui| {
                            item_menu(ui, &full_path, e.is_dir(), search, &settings.tags, &[], &mut ctx_actions);
                        });
                    }
                }
            }
        });
        t.scroll_off = out.state.clamped_offset().y;
        t.view_h = out.inner_rect.height();
        self.update_hover(hovered_video);
        self.after_view(bg, clicked, double, None, modifiers, search, ctx_actions, commit_rename, cancel_rename, full, actions);
    }

    // --- Vista de galería: la vista previa grande arriba y una tira de miniaturas abajo ---

    pub(super) fn file_gallery(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        const STRIP_H: f32 = 104.0;
        const CAP_H: f32 = 44.0;
        const THUMB: f32 = 72.0;
        const STEP: f32 = 88.0;
        let full = ui.max_rect();
        let bg = ui.interact(full, Id::unique(("fondo", self.tabs[self.active].id)), Sense::click());
        let modifiers = ui.input(|i| i.modifiers);
        let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
        let search = self.tabs[self.active].is_search();
        let pal = self.pal.clone();
        self.grid_cols = 1;
        {
            // En la galería siempre hay algo a la vista: sin selección, el primero.
            let t = &mut self.tabs[self.active];
            if t.selected.is_empty()
                && !t.loading
                && t.generation != 0
                && t.reselect.is_empty()
                && let Some(&first) = t.view.first()
            {
                t.click(first, false, false);
            }
        }
        let mut clicked: Option<(u32, bool)> = None;
        let mut double: Option<u32> = None;
        let mut commit_rename = false;
        let mut cancel_rename = false;
        let mut ctx_actions: Vec<Action> = Vec::new();

        let stage = Rect::from_min_max(full.min + vec2(16.0, 14.0), pos2(full.right() - 16.0, full.bottom() - STRIP_H - CAP_H));
        let cap = Rect::from_min_max(pos2(full.left() + 16.0, stage.bottom()), pos2(full.right() - 16.0, stage.bottom() + CAP_H));
        let strip = Rect::from_min_max(pos2(full.left(), full.bottom() - STRIP_H), full.max);
        ui.painter().hline(strip.x_range(), strip.top(), Stroke::new(1.0, pal.sep));

        // Lo grande: lo mismo que la vista rápida (imagen, vídeo, PDF, texto).
        let cur = self.preview_target();
        if let Some((path, is_dir)) = cur.clone() {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
            let ext = crate::core::entry::ext_of(&name);
            let key = IconKey::for_entry(path.parent().unwrap_or(&path), &name, is_dir, &ext);
            let sample = matches!(key, IconKey::Ext(_)).then(|| path.clone());
            let fallback = icon_lookup(&mut self.icon_cache, &self.icons, key, IconSize::Large, sample);
            // En la vista doble, el otro lado no tiene la vista previa grande: solo su icono.
            let st = self.pv.get(&crate::win::preview::Slot::Look).filter(|s| s.path == path);
            if let Some(text) = st.and_then(|s| s.text.clone()).filter(|_| !is_dir) {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(stage));
                egui::Frame::new().fill(pal.control.gamma_multiply(0.5)).corner_radius(8).inner_margin(Margin::same(10)).show(&mut child, |ui| {
                    egui::ScrollArea::both().id_salt("texto-galeria").auto_shrink(false).show(ui, |ui| {
                        match super::highlight::lang_of(&ext) {
                            Some(lang) => {
                                let job = super::highlight::cached(ui.ctx(), &text, lang, pal.dark, 12.5, pal.text);
                                ui.add(egui::Label::new(job).extend());
                            }
                            None => {
                                ui.add(egui::Label::new(RichText::new(text).monospace().size(12.5).color(pal.text)).extend());
                            }
                        }
                    });
                });
            } else {
                let resp = ui.interact(stage, Id::unique("medio-galeria"), Sense::click());
                super::panels::paint_media(ui, stage, &resp, st, fallback, &pal, true);
                if resp.double_clicked() {
                    actions.push(Action::OpenPath(path.clone()));
                }
                if st.is_some_and(|s| s.loading) {
                    ui.painter().text(stage.center() + vec2(0.0, 60.0), Align2::CENTER_CENTER, "Cargando…", body(11.0), pal.text3);
                }
            }
            // Pie: nombre (o el cuadro para cambiarlo), tipo, tamaño y fecha.
            let t = &self.tabs[self.active];
            let renaming = self.rename.as_ref().is_some_and(|rn| rn.tab == t.id && t.cursor == Some(rn.item));
            if renaming {
                let er = Rect::from_center_size(pos2(cap.center().x, cap.top() + 13.0), vec2(320.0, 22.0));
                let rn = self.rename.as_mut().unwrap();
                let (c, cc) = rename_field(ui, er, rn, is_dir, &pal);
                commit_rename |= c;
                cancel_rename |= cc;
            } else {
                let g = galley_trunc(ui.painter(), &name, semibold(13.0), pal.text, cap.width());
                ui.painter().galley(pos2(cap.center().x - g.size().x / 2.0, cap.top() + 4.0), g, pal.text);
            }
            let t = &self.tabs[self.active];
            if let Some(i) = t.cursor.filter(|c| (*c as usize) < t.items.len()) {
                let e = &t.items[i as usize].entry;
                let mut info = kind_name(&self.type_names, e.is_dir(), &e.ext());
                if !e.is_dir() {
                    info.push_str(&format!(" · {}", format::size_human(e.size)));
                }
                info.push_str(&format!(" · {}", format::date(e.modified)));
                if let Some(pos) = t.view.iter().position(|v| *v == i) {
                    info.push_str(&format!("   ·   {} de {}", pos + 1, t.view.len()));
                }
                ui.painter().text(pos2(cap.center().x, cap.top() + 31.0), Align2::CENTER_CENTER, info, body(11.0), pal.text2);
            }
        }

        // La tira de miniaturas.
        let ExplorerApp { tabs, active, icon_cache, icons, cut, settings, compare, .. } = self;
        let marks = compare.as_ref().and_then(|c| c.marks.get(&tabs[*active].id));
        let t = &mut tabs[*active];
        let total = t.view.len();
        let mut strip_ui = ui.new_child(egui::UiBuilder::new().max_rect(strip.shrink2(vec2(8.0, 4.0))));
        let mut area = egui::ScrollArea::horizontal().id_salt(("galeria", t.id, search)).auto_shrink(false);
        if let Some(r) = t.scroll_to.take() {
            let x0 = r as f32 * STEP;
            let w = strip.width() - 16.0;
            let off = if x0 < t.scroll_off { x0 } else if x0 + STEP > t.scroll_off + w { x0 + STEP - w } else { t.scroll_off };
            area = area.horizontal_scroll_offset(off.max(0.0));
        }
        let out = area.show_viewport(&mut strip_ui, |ui, vp| {
            ui.set_min_size(vec2(total as f32 * STEP + 8.0, STRIP_H - 12.0));
            let origin = ui.max_rect().min;
            let first = (vp.left() / STEP).floor().max(0.0) as usize;
            let last = ((vp.right() / STEP).ceil() as usize + 1).min(total);
            for r in first..last {
                let i = t.view[r];
                let cell = Rect::from_min_size(origin + vec2(r as f32 * STEP, 0.0), vec2(STEP, STRIP_H - 12.0));
                let it = &t.items[i as usize];
                let e = &it.entry;
                let full_path = t.item_path(i);
                let parent_dir: &Path = it.parent.as_deref().unwrap_or(&t.path);
                let ext = e.ext();
                let selected = t.selected.contains(&i);
                let dim = e.is_hidden() || cut.contains(&full_path);
                let box_r = Rect::from_center_size(pos2(cell.center().x, cell.top() + 6.0 + THUMB / 2.0), vec2(THUMB, THUMB));
                let resp = ui.interact(box_r.expand(4.0), Id::unique(("tira", t.id, i)), Sense::click_and_drag());
                if e.is_dir() {
                    super::dnd::folder(ui, box_r.expand(4.0), full_path.clone());
                }
                if t.cursor == Some(i) {
                    ui.painter().rect_stroke(box_r.expand(4.0), 7.0, Stroke::new(2.5, if focused { pal.accent } else { pal.text3 }), StrokeKind::Inside);
                } else if selected {
                    ui.painter().rect_filled(box_r.expand(4.0), 7.0, pal.sel_inactive);
                } else if resp.hovered() {
                    ui.painter().rect_filled(box_r.expand(4.0), 7.0, pal.control);
                }
                let tint = if dim { Color32::from_white_alpha(120) } else { Color32::WHITE };
                let thumb_key = (!e.is_dir() && has_thumbnail(&ext)).then(|| IconKey::Thumb(full_path.clone()));
                let mut drawn = false;
                if let Some(tk) = thumb_key
                    && let Some(tex) = icon_lookup(icon_cache, icons, tk.clone(), IconSize::Large, None)
                    && let Some(Some(h)) = icon_cache.get(&(tk, IconSize::Large))
                {
                    let sz = h.resolution_vec2();
                    let scale = (THUMB - 6.0) / sz.x.max(sz.y);
                    let ir = Rect::from_center_size(box_r.center(), sz * scale);
                    ui.painter().image(tex, ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                    drawn = true;
                }
                if !drawn {
                    let key = IconKey::for_entry(parent_dir, &e.name, e.is_dir(), &ext);
                    let sample = matches!(key, IconKey::Ext(_)).then(|| full_path.clone());
                    if let Some(tex) = icon_lookup(icon_cache, icons, key, IconSize::Large, sample) {
                        ui.painter().image(tex, Rect::from_center_size(box_r.center(), vec2(56.0, 56.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                    }
                }
                if let Some(d) = marks.and_then(|m| m.get(&e.name.to_lowercase())) {
                    ui.painter().circle_filled(pos2(box_r.right() - 2.0, box_r.top() + 2.0), 4.5, d.color(&pal));
                }
                let g = galley_trunc(ui.painter(), &e.name, body(10.5), if dim { pal.text3 } else { pal.text2 }, STEP - 8.0);
                ui.painter().galley(pos2(cell.center().x - g.size().x / 2.0, box_r.bottom() + 6.0), g, pal.text2);
                if resp.clicked() {
                    clicked = Some((i, false));
                }
                if resp.secondary_clicked() {
                    clicked = Some((i, true));
                }
                if resp.double_clicked() {
                    double = Some(i);
                }
                if resp.drag_started_by(PointerButton::Primary) {
                    ctx_actions.push(Action::DragOut(i));
                }
                if resp.secondary_clicked() && modifiers.shift {
                    ctx_actions.push(Action::ShellMenu(Vec::new()));
                } else if !modifiers.shift {
                    resp.context_menu(|ui| {
                        item_menu(ui, &full_path, e.is_dir(), search, &settings.tags, &[], &mut ctx_actions);
                    });
                }
            }
            // La rueda del ratón también mueve la tira de lado.
            if ui.rect_contains_pointer(ui.max_rect()) {
                let d = ui.input(|i| i.smooth_scroll_delta);
                if d.y != 0.0 && d.x == 0.0 {
                    ui.scroll_with_delta(vec2(d.y, 0.0));
                }
            }
        });
        t.scroll_off = out.state.clamped_offset().x;
        t.view_h = out.inner_rect.width();
        self.after_view(bg, clicked, double, None, modifiers, search, ctx_actions, commit_rename, cancel_rename, full, actions);
    }

    // --- Barra de direcciones (clic en la ruta, Ctrl+L): como la de Windows, con rutas recientes
    // y las subcarpetas que coinciden con lo escrito ---

    fn address_field(&mut self, ui: &mut Ui, w: f32) {
        let pal = self.pal.clone();
        let id = Id::unique("direccion");
        let (rect, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
        ui.painter().rect_filled(rect, 8.0, pal.field);
        ui.painter().rect_stroke(rect.expand(1.5), 9.5, Stroke::new(2.5, pal.accent.gamma_multiply(0.5)), StrokeKind::Outside);
        let sugg = self.address_suggestions();
        let n = sugg.len();
        // Flechas, Tab y Enter antes que el cuadro de texto, para que no las use él.
        let focused = ui.ctx().memory(|m| m.has_focus(id));
        let (mut pick, mut complete) = (None::<String>, false);
        if focused {
            ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) && n > 0 {
                    self.addr_sel = Some(self.addr_sel.map_or(0, |s| (s + 1) % n));
                }
                if i.consume_key(Modifiers::NONE, Key::ArrowUp) && n > 0 {
                    self.addr_sel = Some(self.addr_sel.map_or(n - 1, |s| (s + n - 1) % n));
                }
                if i.consume_key(Modifiers::NONE, Key::Tab) {
                    complete = true;
                }
                if let (Some(s), true) = (self.addr_sel, i.key_pressed(Key::Enter)) {
                    if let Some(p) = sugg.get(s) {
                        pick = Some(p.clone());
                    }
                }
            });
        }
        let text_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top() + 6.0), pos2(rect.right() - 30.0, rect.bottom() - 5.0));
        let text = self.address_edit.as_mut().unwrap();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(Layout::left_to_right(Align::Center)));
        let r = child.add(
            egui::TextEdit::singleline(text)
                .id(id)
                .frame(egui::Frame::NONE)
                .desired_width(text_rect.width())
                .hint_text(RichText::new("Ruta, %VARIABLE% o comando (cmd, code .)").color(pal.text3)),
        );
        let select_all = |ui: &Ui, text: &str, all: bool| {
            if let Some(mut st) = egui::text_edit::TextEditState::load(ui.ctx(), id) {
                let end = text.chars().count();
                let from = if all { 0 } else { end };
                st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(from), egui::text::CCursor::new(end))));
                st.store(ui.ctx(), id);
            }
        };
        let first_frame = self.focus_address;
        if self.focus_address {
            self.focus_address = false;
            self.addr_sel = None;
            r.request_focus();
            select_all(ui, text, true);
        }
        if r.changed() {
            self.addr_sel = None;
        }
        if complete {
            // Tab completa con la sugerencia marcada (o la primera) y deja paso al siguiente nivel.
            if let Some(p) = self.addr_sel.and_then(|s| sugg.get(s)).or(sugg.first()) {
                let mut t = p.clone();
                if !t.ends_with('\\') && Path::new(&t).is_dir() {
                    t.push('\\');
                }
                *text = t;
                self.addr_sel = None;
                select_all(ui, text, false);
            }
            r.request_focus();
        }
        // Botón de cerrar a la derecha.
        let c = pos2(rect.right() - 15.0, rect.center().y);
        let cr = ui.interact(Rect::from_center_size(c, vec2(22.0, 22.0)), id.with("cerrar"), Sense::click());
        if cr.hovered() {
            ui.painter().rect_filled(Rect::from_center_size(c, vec2(22.0, 22.0)), 5.0, pal.control_hover);
        }
        ui.painter().text(c, Align2::CENTER_CENTER, '\u{E711}', glyph_font(10.0), pal.text2);
        let mut close = cr.on_hover_text("Cancelar (Esc)").clicked();

        // La lista desplegable bajo la barra.
        let mut list_rect = Rect::NOTHING;
        if n > 0 && !close {
            let sel = self.addr_sel;
            let resp = egui::Area::new(id.with("lista")).order(egui::Order::Foreground).fixed_pos(pos2(rect.left(), rect.bottom() + 4.0)).show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).corner_radius(8).inner_margin(Margin::same(4)).show(ui, |ui| {
                    ui.set_width(rect.width().max(520.0) - 8.0);
                    egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                        for (k, s) in sugg.iter().enumerate() {
                            let (row, rr) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                            if sel == Some(k) || rr.hovered() {
                                ui.painter().rect_filled(row, 5.0, if sel == Some(k) { pal.accent.gamma_multiply(0.22) } else { pal.control_hover });
                            }
                            let glyph = if s.starts_with("\\\\") { '\u{E968}' } else { '\u{E8B7}' };
                            ui.painter().text(pos2(row.left() + 16.0, row.center().y), Align2::CENTER_CENTER, glyph, glyph_font(13.0), pal.text2);
                            let g = galley_trunc(ui.painter(), s, body(13.0), pal.text, row.width() - 40.0);
                            ui.painter().galley(pos2(row.left() + 32.0, row.center().y - g.size().y / 2.0), g, pal.text);
                            if sel == Some(k) {
                                ui.scroll_to_rect(row, None);
                            }
                            if rr.clicked() {
                                pick = Some(s.clone());
                            }
                        }
                    });
                });
            });
            list_rect = resp.response.rect;
        }

        if let Some(p) = pick {
            self.addr_sel = None;
            self.address_go(p);
            return;
        }
        if r.lost_focus() {
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                let t = self.address_edit.clone().unwrap_or_default();
                self.address_go(t);
                return;
            }
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        }
        // Un clic fuera de la barra y de la lista la cierra.
        if !first_frame && !complete && ui.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !rect.contains(pos) && !list_rect.contains(pos) {
                    close = true;
                }
            }
        }
        if close {
            self.address_edit = None;
            self.addr_sel = None;
        }
    }

    /// Lo que se ofrece bajo la barra: sin escribir nada, las carpetas recientes; al escribir,
    /// las subcarpetas que empiezan así y las recientes que lo contienen.
    fn address_suggestions(&mut self) -> Vec<String> {
        let text = self.address_edit.clone().unwrap_or_default();
        let here = self.tab().path.display().to_string();
        let recent = |f: &dyn Fn(&str) -> bool| -> Vec<String> {
            self.settings.recent.iter().map(|p| p.display().to_string()).filter(|s| f(s)).collect()
        };
        let t = text.trim().trim_matches('"');
        if t.is_empty() || t == here {
            let mut v = recent(&|_| true);
            v.truncate(12);
            return v;
        }
        let mut out = Vec::new();
        if let Some(cut) = t.rfind(['\\', '/']) {
            let (dir_txt, prefix) = (&t[..=cut], &t[cut + 1..]);
            let mut dir = PathBuf::from(super::expand_env(dir_txt));
            if dir.is_relative() && !dir_txt.starts_with(['\\', '/']) {
                dir = self.tab().path.join(dir);
            }
            // \\servidor\ sin carpeta compartida no se lista (puede tardar mucho).
            let unc_ok = !dir_txt.starts_with("\\\\") || dir_txt.trim_start_matches('\\').split(['\\', '/']).filter(|s| !s.is_empty()).count() >= 2;
            if dir.is_absolute() && unc_ok {
                if self.addr_dir.as_ref().map(|(d, _)| d != &dir).unwrap_or(true) {
                    let mut names: Vec<String> = std::fs::read_dir(&dir)
                        .map(|rd| rd.flatten().filter(|e| e.file_type().map(|f| f.is_dir()).unwrap_or(false)).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
                        .unwrap_or_default();
                    names.sort_by_key(|s| s.to_lowercase());
                    self.addr_dir = Some((dir.clone(), names));
                }
                let pre = prefix.to_lowercase();
                if let Some((_, names)) = &self.addr_dir {
                    out.extend(names.iter().filter(|s| s.to_lowercase().starts_with(&pre)).take(30).map(|s| format!("{dir_txt}{s}")));
                }
            }
        }
        let low = t.to_lowercase();
        for s in recent(&|s: &str| s.to_lowercase().contains(&low)) {
            if out.len() >= 40 {
                break;
            }
            if !out.iter().any(|o| o.eq_ignore_ascii_case(&s)) {
                out.push(s);
            }
        }
        out
    }

    // --- Diálogos (alertas al estilo macOS) ---

    fn dialogs(&mut self, ctx: &egui::Context) {
        let pal = self.pal.clone();
        if let Some(paths) = self.confirm_delete.clone() {
            let mut decided: Option<bool> = None;
            alert(ctx, "eliminar", |ui| {
                let what = if paths.len() == 1 {
                    format!("«{}»", paths[0].file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
                } else {
                    format!("estos {} elementos", paths.len())
                };
                alert_icon(ui, &pal);
                let inside = paths.iter().any(|p| crate::archive::is_inside(p));
                let q = if inside { format!("¿Quitar {what} del comprimido?") } else { format!("¿Seguro que quieres eliminar {what} para siempre?") };
                ui.label(RichText::new(q).font(semibold(13.0)).color(pal.text));
                ui.add_space(4.0);
                let note = if inside { "Se borra de dentro del comprimido y no se podrá deshacer." } else { "No pasará por la Papelera y no se podrá deshacer." };
                ui.label(RichText::new(note).font(body(11.5)).color(pal.text2));
                ui.add_space(14.0);
                ui.columns(2, |c| {
                    if wide_button(&mut c[0], &pal, "Cancelar", false).clicked() || c[0].input(|i| i.key_pressed(Key::Escape)) {
                        decided = Some(false);
                    }
                    if wide_button(&mut c[1], &pal, "Eliminar", true).clicked() || c[1].input(|i| i.key_pressed(Key::Enter)) {
                        decided = Some(true);
                    }
                });
            });
            if decided == Some(true) {
                self.delete_permanently(paths);
            }
            if decided.is_some() {
                self.confirm_delete = None;
            }
        }
        if self.show_about {
            let mut close = false;
            alert(ctx, "acerca", |ui| {
                ui.label(RichText::new("Lince Explorer").font(semibold(17.0)).color(pal.text));
                ui.label(RichText::new(format!("Versión {}", env!("CARGO_PKG_VERSION"))).font(body(11.5)).color(pal.text2));
                ui.add_space(8.0);
                ui.label(RichText::new("Explorador de archivos para Windows escrito en Rust, con el aspecto del Finder de macOS. Código abierto (MIT): github.com/DemiLexor/Lince-Explorer").font(body(12.0)).color(pal.text));
                ui.add_space(4.0);
                ui.label(RichText::new("Desarrollado por CloudBird Technologies · Creado por DemiLexor").font(body(11.5)).color(pal.text2));
                ui.add_space(10.0);
                egui::Grid::new("atajos").num_columns(2).spacing(vec2(14.0, 3.0)).show(ui, |ui| {
                    for (k, d) in [
                        ("Ctrl+L", "Ir a la carpeta"),
                        ("Ctrl+F", "Buscar"),
                        ("Ctrl+1 / Ctrl+2", "Iconos / lista"),
                        ("Ctrl+T / Ctrl+W", "Abrir / cerrar pestaña"),
                        ("Alt+← / Alt+→ / Alt+↑", "Atrás / adelante / subir"),
                        ("Ctrl+P / Ctrl+Alt+Espacio", "Paleta de comandos (desde cualquier sitio)"),
                        ("F2", "Cambiar nombre (varios: en bloque)"),
                        ("Ctrl+Z / Ctrl+Y", "Deshacer / rehacer"),
                        ("Ctrl+D / F6", "Vista doble / cambiar de lado"),
                        ("Espacio", "Vista rápida"),
                        ("Mayús+F10", "Menú de Windows"),
                        ("Ctrl+Mayús+S", "Tamaños de carpetas"),
                        ("Supr / Mayús+Supr", "Papelera / eliminar"),
                        ("Ctrl+C / X / V", "Copiar / cortar / pegar"),
                        ("Ctrl+Mayús+N", "Nueva carpeta"),
                        ("Ctrl+B / Ctrl+H", "Barra lateral / ocultos"),
                    ] {
                        ui.label(RichText::new(k).font(semibold(11.5)).color(pal.text2));
                        ui.label(RichText::new(d).font(body(11.5)).color(pal.text));
                        ui.end_row();
                    }
                });
                ui.add_space(14.0);
                if wide_button(ui, &pal, "Aceptar", true).clicked() || ui.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::Enter)) {
                    close = true;
                }
            });
            if close {
                self.show_about = false;
            }
        }
    }
}

// --- Piezas sueltas ---

enum SideIcon {
    Glyph(char),
    Dot(Color32),
}

/// Fila de la barra lateral: icono azul (o punto de color) y nombre; la elegida, en gris.
fn side_item(ui: &mut Ui, pal: &Palette, icon: SideIcon, label: &str, selected: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), side_h(pal)), Sense::click());
    paint_side_bg(ui.painter(), pal, rect, selected, r.hovered());
    let ic = pos2(rect.left() + 16.0, rect.center().y);
    match icon {
        SideIcon::Glyph(g) => {
            ui.painter().text(ic, Align2::CENTER_CENTER, g, glyph_font(15.0), pal.accent);
        }
        SideIcon::Dot(c) => {
            ui.painter().circle_filled(ic, 5.5, c);
        }
    }
    let fg = side_fg(pal, selected);
    let g = galley_trunc(ui.painter(), label, body(13.0), fg, rect.width() - 56.0);
    ui.painter().galley(pos2(rect.left() + 32.0, rect.center().y - g.size().y / 2.0), g, fg);
    r
}

/// Alto de una fila de la barra lateral: Material es más holgado.
fn side_h(pal: &Palette) -> f32 {
    if pal.style == UiStyle::Material { 34.0 } else { 28.0 }
}

pub(super) fn side_fg(pal: &Palette, selected: bool) -> Color32 {
    if selected && pal.style == UiStyle::Material { pal.sel_text } else { pal.text }
}

/// Fondo de una fila de la barra lateral: macOS gris; WinUI gris con la barrita de acento;
/// Material cápsula tonal.
pub(super) fn paint_side_bg(p: &egui::Painter, pal: &Palette, rect: Rect, selected: bool, hovered: bool) {
    match pal.style {
        UiStyle::Mac => {
            if selected {
                p.rect_filled(rect, pal.r(6.0), pal.sidebar_sel);
            } else if hovered {
                p.rect_filled(rect, pal.r(6.0), pal.sidebar_sel.gamma_multiply(0.45));
            }
        }
        UiStyle::WinUi => {
            if selected || hovered {
                p.rect_filled(rect, pal.r(6.0), if selected { pal.sidebar_sel } else { pal.sidebar_sel.gamma_multiply(0.6) });
            }
            if selected {
                let pill = Rect::from_center_size(pos2(rect.left() + 1.5, rect.center().y), vec2(3.0, 16.0));
                p.rect_filled(pill, 1.5, pal.accent);
            }
        }
        UiStyle::Material => {
            if selected {
                p.rect_filled(rect, pal.pill(8.0, rect.height()), pal.sidebar_sel);
            } else if hovered {
                p.rect_filled(rect, pal.pill(8.0, rect.height()), pal.control);
            }
        }
    }
}

/// Un disco en la barra lateral, como en el Finder: su icono gris dibujado (disco duro,
/// disco óptico, memoria USB o red), el nombre y debajo una barra fina con lo ocupado (roja si
/// queda menos del 10 %).
fn drive_item(ui: &mut Ui, pal: &Palette, kind: DriveKind, label: &str, used: Option<f32>, selected: bool) -> egui::Response {
    let h = if used.is_some() { side_h(pal) + 6.0 } else { side_h(pal) };
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    paint_side_bg(ui.painter(), pal, rect, selected, r.hovered());
    let p = ui.painter();
    let ic = pos2(rect.left() + 16.0, rect.center().y);
    let ink = pal.text2;
    match kind {
        DriveKind::Optical => {
            // Disco: aro con el agujero del centro.
            p.circle_filled(ic, 7.5, ink.gamma_multiply(0.18));
            p.circle_stroke(ic, 7.0, Stroke::new(1.3, ink));
            p.circle_stroke(ic, 2.2, Stroke::new(1.2, ink));
        }
        DriveKind::Network => {
            p.text(ic, Align2::CENTER_CENTER, '\u{E8CE}', glyph_font(15.0), ink);
        }
        DriveKind::Removable => {
            // Memoria USB: cuerpo y conector.
            let body = Rect::from_center_size(ic + vec2(0.0, 2.0), vec2(9.0, 11.0));
            p.rect_filled(body, 2.0, ink);
            let plug = Rect::from_center_size(pos2(ic.x, body.top() - 2.5), vec2(5.5, 4.0));
            p.rect_stroke(plug, 0.5, Stroke::new(1.1, ink), StrokeKind::Inside);
        }
        _ => {
            // Disco duro, como el «Macintosh HD»: una caja con la tapa más clara.
            let body = Rect::from_center_size(ic, vec2(18.0, 11.0));
            p.rect_filled(body, 2.5, ink);
            let top = Rect::from_min_max(body.min, pos2(body.right(), body.top() + 4.5));
            p.rect_filled(top.shrink(1.2), 1.5, pal.sidebar.gamma_multiply(0.55));
            p.circle_filled(pos2(body.right() - 3.5, body.bottom() - 3.0), 1.1, pal.sidebar);
        }
    }
    let text_left = rect.left() + 32.0;
    let right = rect.right() - 10.0;
    let fg = side_fg(pal, selected);
    let g = galley_trunc(p, label, body(13.0), fg, right - text_left);
    match used {
        Some(frac) => {
            let gy = rect.center().y - 3.0 - g.size().y / 2.0;
            p.galley(pos2(text_left, gy), g, fg);
            let bar = Rect::from_min_max(pos2(text_left, rect.bottom() - 9.0), pos2(right, rect.bottom() - 6.0));
            p.rect_filled(bar, 1.5, pal.sep);
            let color = if frac > 0.9 { pal.red } else { pal.accent };
            let fill = Rect::from_min_max(bar.min, pos2(bar.left() + bar.width() * frac.clamp(0.02, 1.0), bar.bottom()));
            p.rect_filled(fill, 1.5, color);
        }
        None => p.galley(pos2(text_left, rect.center().y - g.size().y / 2.0), g, fg),
    }
    r
}

fn known_glyph(name: &str) -> char {
    match name {
        "Escritorio" => '\u{E7F4}',
        "Descargas" => '\u{E896}',
        "Documentos" => '\u{E8A5}',
        "Imágenes" => '\u{EB9F}',
        "Música" => '\u{EC4F}',
        "Vídeos" => '\u{E714}',
        "Carpeta personal" => '\u{E80F}',
        _ => '\u{E8B7}',
    }
}

/// Puntos de colores de las etiquetas, solapados como en el Finder.
pub(super) fn draw_tag_dots(p: &egui::Painter, left_center: Pos2, tagv: &[u8], defs: &[TagDef], ring: Color32) {
    for (k, &tg) in tagv.iter().enumerate() {
        if let Some(d) = defs.get(tg as usize) {
            let c = left_center + vec2(4.0 + k as f32 * 7.0, 0.0);
            p.circle_filled(c, 5.0, ring);
            p.circle_filled(c, 4.0, tag_color(d));
        }
    }
}

fn rename_field(ui: &mut Ui, rect: Rect, rn: &mut super::Rename, is_dir: bool, pal: &Palette) -> (bool, bool) {
    let id = Id::unique("renombrar");
    ui.painter().rect_filled(rect, 4.0, pal.bg);
    ui.painter().rect_stroke(rect, 4.0, Stroke::new(2.0, pal.accent.gamma_multiply(0.6)), StrokeKind::Outside);
    let resp = ui.put(rect.shrink2(vec2(4.0, 2.0)), egui::TextEdit::singleline(&mut rn.text).id(id).frame(egui::Frame::NONE).desired_width(rect.width() - 8.0));
    let (mut commit, mut cancel) = (false, false);
    if rn.first {
        rn.first = false;
        resp.request_focus();
        // Como el Finder: queda seleccionado el nombre sin la extensión.
        let stem = if is_dir {
            rn.text.chars().count()
        } else {
            rn.text.rfind('.').filter(|&p| p > 0).map_or(rn.text.chars().count(), |p| rn.text[..p].chars().count())
        };
        let mut st = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
        st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(stem))));
        st.store(ui.ctx(), id);
    } else if resp.lost_focus() {
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            cancel = true;
        } else {
            commit = true;
        }
    }
    (commit, cancel)
}

pub(super) fn kind_name(type_names: &std::collections::HashMap<String, String>, is_dir: bool, ext: &str) -> String {
    if is_dir {
        return "Carpeta".into();
    }
    match type_names.get(ext) {
        Some(n) if !n.is_empty() => n.clone(),
        _ if ext.is_empty() => "Documento".into(),
        _ => format!("Archivo {}", ext.to_uppercase()),
    }
}

/// Botón de filtro con forma de cápsula; resaltado si el filtro está puesto.
fn filter_chip(ui: &mut Ui, pal: &Palette, label: &str, on: bool) -> egui::Response {
    let g = ui.painter().layout_no_wrap(label.to_string(), body(12.0), if on { pal.accent } else { pal.text });
    let (rect, r) = ui.allocate_exact_size(vec2(g.size().x + 20.0, 22.0), Sense::click());
    let fill = if on { pal.accent.gamma_multiply(0.15) } else if r.hovered() { pal.control_hover } else { pal.control };
    ui.painter().rect_filled(rect, 11.0, fill);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, pal.text);
    r
}

/// Botón de la barra de comandos: icono y, si lo lleva, texto y flechita de menú.
fn cmd_width(ui: &Ui, label: Option<&str>, dropdown: bool) -> f32 {
    match label {
        Some(l) => 12.0 + 18.0 + 8.0 + ui.painter().layout_no_wrap(l.to_string(), body(12.5), Color32::WHITE).size().x + if dropdown { 18.0 } else { 0.0 } + 10.0 + 2.0,
        None => 38.0 + 2.0,
    }
}

fn cmd_button(ui: &mut Ui, pal: &Palette, glyph: char, label: Option<&str>, dropdown: bool, enabled: bool) -> egui::Response {
    let g = label.map(|l| ui.painter().layout_no_wrap(l.to_string(), body(12.5), pal.text));
    let w = cmd_width(ui, label, dropdown) - 2.0;
    let (rect, r) = ui.allocate_exact_size(vec2(w, 32.0), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && r.hovered() {
        ui.painter().rect_filled(rect, pal.pill(6.0, rect.height()), if r.is_pointer_button_down_on() { pal.control_hover } else { pal.control });
    }
    let (fg, ico) = if enabled { (pal.text, pal.text2) } else { (pal.text3, pal.text3) };
    let gx = if g.is_some() { rect.left() + 12.0 + 9.0 } else { rect.center().x };
    ui.painter().text(pos2(gx, rect.center().y), Align2::CENTER_CENTER, glyph, glyph_font(15.0), ico);
    if let Some(g) = g {
        let x = rect.left() + 12.0 + 18.0 + 8.0;
        ui.painter().galley_with_override_text_color(pos2(x, rect.center().y - g.size().y / 2.0), g.clone(), fg);
        if dropdown {
            ui.painter().text(pos2(x + g.size().x + 10.0, rect.center().y + 1.0), Align2::CENTER_CENTER, '\u{E70D}', glyph_font(9.0), pal.text2);
        }
    }
    r
}

fn cmd_sep(ui: &mut Ui, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(13.0, 24.0), Sense::hover());
    ui.painter().vline(rect.center().x, rect.y_range(), Stroke::new(1.0, pal.sep));
}

/// Fila de menú con icono a la izquierda y atajo a la derecha.
fn menu_glyph(ui: &mut Ui, pal: &Palette, glyph: char, text: &str, shortcut: &str) -> bool {
    let mut job = egui::text::LayoutJob::default();
    job.append(&glyph.to_string(), 0.0, egui::TextFormat { font_id: glyph_font(14.0), color: pal.text2, valign: Align::Center, ..Default::default() });
    job.append(text, 10.0, egui::TextFormat { font_id: body(13.0), color: ui.visuals().text_color(), valign: Align::Center, ..Default::default() });
    let b = egui::Button::new(job).shortcut_text(RichText::new(shortcut).color(ui.visuals().weak_text_color()));
    let clicked = ui.add(b).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// Fila de menú con el atajo a la derecha en gris. Devuelve si se eligió.
pub(super) fn menu_item(ui: &mut Ui, text: &str, shortcut: &str) -> bool {
    let b = egui::Button::new(text).shortcut_text(RichText::new(shortcut).color(ui.visuals().weak_text_color()));
    let clicked = ui.add(b).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

pub(super) fn menu_check(ui: &mut Ui, on: bool, text: &str, shortcut: &str) -> bool {
    // La marca ocupa siempre su sitio (transparente si no está puesta): los textos quedan alineados.
    let color = ui.visuals().text_color();
    let mut job = egui::text::LayoutJob::default();
    let fmt = |c: Color32| egui::TextFormat { font_id: body(13.0), color: c, ..Default::default() };
    job.append("✓", 0.0, fmt(if on { color } else { Color32::TRANSPARENT }));
    job.append(text, 8.0, fmt(color));
    let b = egui::Button::new(job).shortcut_text(RichText::new(shortcut).color(ui.visuals().weak_text_color()));
    let clicked = ui.add(b).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// Colores para poner o quitar a lo seleccionado, y "Quitar etiquetas".
fn tag_rows(ui: &mut Ui, defs: &[TagDef], tags: &crate::settings::Tags, paths: &[PathBuf], actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (k, d) in defs.iter().enumerate() {
            let (rect, r) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
            let on = !paths.is_empty() && paths.iter().all(|p| tags.has(p, k as u8));
            let c = rect.center();
            ui.painter().circle_filled(c, if r.hovered() { 8.5 } else { 7.5 }, tag_color(d));
            if on {
                let s = Stroke::new(1.6, Color32::WHITE);
                ui.painter().line(vec![c + vec2(-3.5, 0.0), c + vec2(-1.0, 2.5), c + vec2(3.5, -2.5)], s);
            }
            if r.on_hover_text(&d.name).clicked() {
                actions.push(Action::ToggleTag(k as u8));
            }
        }
    });
    if ui.button("Quitar etiquetas").clicked() {
        actions.push(Action::ClearTags);
        ui.close();
    }
}

pub(super) fn item_menu(ui: &mut Ui, path: &Path, is_dir: bool, search: bool, defs: &[TagDef], _sel: &[PathBuf], out: &mut Vec<Action>) {
    ui.set_min_width(220.0);
    let mut push = |ui: &mut Ui, a: Action| {
        out.push(a);
        ui.close();
    };
    // En la Papelera: restaurar o eliminar para siempre.
    if path.components().any(|c| c.as_os_str().eq_ignore_ascii_case("$Recycle.Bin")) {
        if ui.button("Restaurar").clicked() {
            push(ui, Action::TrashRestore);
        }
        if ui.button("Vista rápida").clicked() {
            push(ui, Action::OpenSelected);
        }
        if ui.add(egui::Button::new("Copiar").shortcut_text("Ctrl+C")).clicked() {
            push(ui, Action::Copy);
        }
        ui.separator();
        if ui.add(egui::Button::new("Eliminar para siempre…").shortcut_text("Supr")).clicked() {
            push(ui, Action::AskDelete);
        }
        return;
    }
    if crate::archive::is_inside(path) {
        // Dentro de un comprimido: ZIP, 7z y tar se pueden cambiar; el resto es de solo lectura.
        if ui.button("Abrir").clicked() {
            push(ui, Action::OpenSelected);
        }
        if !is_dir && ui.button("Abrir con…").clicked() {
            push(ui, Action::OpenWith(path.to_path_buf()));
        }
        if search && ui.button("Mostrar en la carpeta").clicked() {
            push(ui, Action::OpenLocation(path.to_path_buf()));
        }
        ui.separator();
        let items = if _sel.is_empty() { vec![path.to_path_buf()] } else { _sel.to_vec() };
        if ui.button("Extraer junto al comprimido").clicked() {
            push(ui, Action::ExtractItems(items));
        }
        if ui.add(egui::Button::new("Copiar").shortcut_text("Ctrl+C")).clicked() {
            push(ui, Action::Copy);
        }
        if ui.add(egui::Button::new("Copiar ruta").shortcut_text("Ctrl+Mayús+C")).clicked() {
            push(ui, Action::CopyPath);
        }
        if crate::archive::split(path).is_some_and(|(a, _)| crate::archive::edit::editable(&a)) {
            ui.separator();
            if ui.add(egui::Button::new("Cambiar nombre").shortcut_text("F2")).clicked() {
                push(ui, Action::StartRename);
            }
            if ui.add(egui::Button::new("Quitar del comprimido…").shortcut_text("Supr")).clicked() {
                push(ui, Action::AskDelete);
            }
        }
        return;
    }
    if ui.button("Abrir").clicked() {
        push(ui, Action::OpenSelected);
    }
    // Lo propio de lo elegido (imagen, comprimido, proyecto): justo arriba, sin submenús.
    if let Some(s) = super::smart::for_item(path, ui.ctx()) {
        ui.separator();
        let mut picked = Vec::new();
        super::smart::menu_items(ui, &s, &mut picked);
        for a in picked {
            push(ui, a);
        }
        ui.separator();
    }
    if is_dir {
        if ui.button("Personalizar carpeta…").on_hover_text("Color, insignia, icono y fondo").clicked() {
            push(ui, Action::CustomizeFolder(path.to_path_buf()));
        }
        if ui.button("Abrir en una pestaña nueva").clicked() {
            push(ui, Action::NewTabAt(path.to_path_buf()));
        }
        if ui.button("Ver uso del disco").clicked() {
            push(ui, Action::DiskMap(path.to_path_buf()));
        }
        if ui.button("Buscar duplicados aquí").clicked() {
            push(ui, Action::FindDuplicates(path.to_path_buf()));
        }
    } else if ui.button("Abrir con…").clicked() {
        push(ui, Action::OpenWith(path.to_path_buf()));
    }
    if search && ui.button("Mostrar en la carpeta").clicked() {
        push(ui, Action::OpenLocation(path.to_path_buf()));
    }
    if crate::archive::is_vault(path) && crate::archive::unlocked(path) && ui.button("Cerrar bóveda").clicked() {
        push(ui, Action::LockVault(path.to_path_buf()));
    }
    if !is_dir && ui.button("Versiones anteriores…").clicked() {
        push(ui, Action::Versions(path.to_path_buf()));
    }
    if ui.add(egui::Button::new("Añadir al estante").shortcut_text("Ctrl+Mayús+E")).clicked() {
        push(ui, Action::ShelfAdd(Vec::new()));
    }
    ui.separator();
    if ui.button("Mover a la Papelera").clicked() {
        push(ui, Action::Recycle);
    }
    ui.separator();
    if ui.button("Propiedades").clicked() {
        push(ui, Action::Properties(path.to_path_buf()));
    }
    if !search && ui.button("Cambiar nombre").clicked() {
        push(ui, Action::StartRename);
    }
    if ui.add(egui::Button::new("Copiar").shortcut_text("Ctrl+C")).clicked() {
        push(ui, Action::Copy);
    }
    if ui.add(egui::Button::new("Cortar").shortcut_text("Ctrl+X")).clicked() {
        push(ui, Action::Cut);
    }
    if is_dir && ui.add_enabled(crate::win::clipboard::has_files(), egui::Button::new("Pegar dentro")).clicked() {
        push(ui, Action::Paste(path.to_path_buf()));
    }
    if ui.add(egui::Button::new("Copiar ruta").shortcut_text("Ctrl+Mayús+C")).clicked() {
        push(ui, Action::CopyPath);
    }
    if !is_dir && ui.button("Enviar al teléfono").clicked() {
        push(ui, Action::SendToPhone(Vec::new()));
    }
    if ui.button("Comprimir en ZIP").clicked() {
        push(ui, Action::Compress);
    }
    if ui.button("Comprimir…").on_hover_text("ZIP o 7z, con contraseña").clicked() {
        push(ui, Action::CompressDialog);
    }
    ui.separator();
    // Etiquetas de color, como el menú del Finder.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for (k, d) in defs.iter().enumerate() {
            let (rect, r) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
            ui.painter().circle_filled(rect.center(), if r.hovered() { 8.0 } else { 7.0 }, tag_color(d));
            if r.on_hover_text(&d.name).clicked() {
                out.push(Action::ToggleTag(k as u8));
                ui.close();
            }
        }
    });
    ui.separator();
    if ui.add(egui::Button::new("Más opciones de Windows…").shortcut_text("Mayús+F10")).clicked() {
        out.push(Action::ShellMenu(Vec::new()));
        ui.close();
    }
    if is_dir {
        if ui.button("Añadir a Favoritos").clicked() {
            out.push(Action::Pin(path.to_path_buf()));
            ui.close();
        }
        if ui.button("Abrir terminal aquí").clicked() {
            out.push(Action::Terminal(path.to_path_buf()));
            ui.close();
        }
    }
    if ui.button("Mostrar en el Explorador de Windows").clicked() {
        out.push(Action::Reveal(path.to_path_buf()));
        ui.close();
    }
    if ui.add(egui::Button::new(RichText::new("Eliminar permanentemente…").color(Color32::from_rgb(230, 70, 60))).shortcut_text("Mayús+Supr")).clicked() {
        out.push(Action::AskDelete);
        ui.close();
    }
}

/// Ventana de alerta centrada, sin barra de título.
pub(super) fn alert(ctx: &egui::Context, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::Window::new(id)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, -40.0))
        .fixed_size(vec2(300.0, 0.0))
        .show(ctx, |ui| {
            ui.vertical_centered(add);
        });
}

pub(super) fn alert_icon(ui: &mut Ui, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
    let c = rect.center();
    let p = ui.painter();
    p.add(egui::Shape::convex_polygon(vec![c + vec2(0.0, -24.0), c + vec2(25.0, 21.0), c + vec2(-25.0, 21.0)], Color32::from_rgb(255, 204, 0), Stroke::NONE));
    p.text(c + vec2(0.0, 5.0), Align2::CENTER_CENTER, "!", semibold(26.0), Color32::from_rgb(60, 50, 0));
    let _ = pal;
    ui.add_space(8.0);
}

/// Botón de macOS: el principal, azul y con texto blanco.
pub(super) fn mac_button(ui: &mut Ui, pal: &Palette, text: &str, primary: bool) -> egui::Response {
    let fill = if primary { pal.accent } else { pal.control_hover };
    let color = if primary { pal.on_accent } else { pal.text };
    ui.add(egui::Button::new(RichText::new(text).color(color)).fill(fill).corner_radius(pal.pill(6.0, 26.0)).min_size(vec2(76.0, 26.0)))
}

pub(super) fn wide_button(ui: &mut Ui, pal: &Palette, text: &str, primary: bool) -> egui::Response {
    let fill = if primary { pal.accent } else { pal.control_hover };
    let color = if primary { pal.on_accent } else { pal.text };
    ui.add_sized([ui.available_width(), 28.0], egui::Button::new(RichText::new(text).color(color)).fill(fill).corner_radius(pal.pill(7.0, 28.0)))
}

/// Carpetas de una ruta para la barra de ruta: ("C:", "C:\"), ("Users", "C:\Users")…
fn crumbs(p: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let mut acc = PathBuf::new();
    for c in p.components() {
        acc.push(c.as_os_str());
        match c {
            std::path::Component::Prefix(_) => {
                acc.push("\\");
                out.push((c.as_os_str().to_string_lossy().into_owned(), acc.clone()));
            }
            std::path::Component::RootDir => {}
            _ => out.push((c.as_os_str().to_string_lossy().into_owned(), acc.clone())),
        }
    }
    out
}

pub(super) fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(n - 1).collect();
        t.push('…');
        t
    }
}

/// Mano sobre lo que se puede pulsar (filas, iconos, barra lateral, pestañas, botones). Los
/// cursores que ya puso alguien (texto, redimensionar, arrastrar) se respetan, y las superficies
/// grandes, como el fondo de la vista que solo sirve para deseleccionar, no cuentan.
pub(crate) fn hand_cursor(ctx: &egui::Context) {
    if ctx.output(|o| o.cursor_icon) != CursorIcon::Default || ctx.input(|i| i.pointer.any_down()) {
        return;
    }
    let hovered: Vec<Id> = ctx.viewport(|vp| vp.interact_widgets.hovered.iter().copied().collect());
    let clickable = hovered.into_iter().filter_map(|id| ctx.read_response(id)).any(|r| {
        let s = r.rect.size();
        r.enabled() && r.sense.senses_click() && s.y <= 140.0 && s.x * s.y <= 60_000.0
    });
    if clickable {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
}
