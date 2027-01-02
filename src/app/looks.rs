//! Configuración › Apariencia: el estilo de la interfaz (Windows 11, Material 3 o macOS con
//! Liquid Glass), claro u oscuro, el color de acento, la transparencia, las esquinas, el tamaño
//! y las filas alternas. Cada cambio se ve al momento.

use egui::{self, Align2, Color32, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, pos2, vec2};

use super::ExplorerApp;
use super::ui::{Look, Palette, body, semibold};
use crate::settings::{Backdrop, Theme, UiStyle};

/// Los colores de acento para elegir (además del de Windows y uno propio).
const ACCENTS: [[u8; 3]; 10] = [
    [0, 103, 192],
    [0, 122, 255],
    [103, 80, 164],
    [191, 90, 242],
    [232, 17, 123],
    [255, 59, 48],
    [247, 99, 12],
    [255, 185, 0],
    [16, 137, 62],
    [0, 153, 188],
];

const STYLES: [(UiStyle, &str, &str); 3] = [
    (UiStyle::WinUi, "Windows 11", "WinUI 3 con Mica"),
    (UiStyle::Material, "Material 3", "Tonos y cápsulas"),
    (UiStyle::Mac, "macOS", "Con Liquid Glass"),
];

fn row(ui: &mut egui::Ui, title: &str, help: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(8.0);
    ui.label(RichText::new(title).font(semibold(12.5)));
    if !help.is_empty() {
        ui.label(RichText::new(help).font(body(11.0)).weak());
    }
    ui.add_space(3.0);
    ui.horizontal_wrapped(add);
}

impl ExplorerApp {
    /// La pestaña «Apariencia». Devuelve si hay que guardar.
    pub(super) fn appearance_tab(&mut self, ui: &mut egui::Ui) -> bool {
        let before = self.settings.clone();
        let pal = self.pal.clone();
        let base = super::look_for(&self.settings);

        row(ui, "Estilo", "Cómo se ven las barras, la selección y los botones", |ui| {
            for (style, name, help) in STYLES {
                let on = self.settings.ui_style == style;
                let (rect, r) = ui.allocate_exact_size(vec2(164.0, 132.0), Sense::click());
                let look = Look { style, glass: None, stripes: style == UiStyle::Mac, ..base };
                preview(ui.painter(), Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(152.0, 92.0)), look);
                let stroke = if on { Stroke::new(2.0, pal.accent) } else if r.hovered() { Stroke::new(1.0, pal.text3) } else { Stroke::new(1.0, pal.sep) };
                ui.painter().rect_stroke(rect, 10.0, stroke, StrokeKind::Inside);
                ui.painter().text(pos2(rect.left() + 10.0, rect.bottom() - 26.0), Align2::LEFT_CENTER, name, semibold(12.0), pal.text);
                ui.painter().text(pos2(rect.left() + 10.0, rect.bottom() - 11.0), Align2::LEFT_CENTER, help, body(10.5), pal.text2);
                if r.clicked() && !on {
                    self.settings.ui_style = style;
                    // Cada estilo con su material: Liquid Glass es el cristal desenfocado.
                    if self.settings.backdrop != Backdrop::Off {
                        self.settings.backdrop = if style == UiStyle::Mac { Backdrop::Acrylic } else { Backdrop::Mica };
                    }
                }
            }
        });

        row(ui, "Tema", "", |ui| {
            for (th, name) in [(Theme::System, "Como Windows"), (Theme::Light, "Claro"), (Theme::Dark, "Oscuro")] {
                if ui.selectable_label(self.settings.theme == th, name).clicked() {
                    self.settings.theme = th;
                }
            }
        });

        row(ui, "Color de acento", "La selección, los botones principales y los detalles", |ui| {
            let sys = crate::win::window::system_accent();
            let mut swatch = |ui: &mut egui::Ui, c: Option<[u8; 3]>, tip: &str| {
                let (rect, r) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                let col = c.or(sys).unwrap_or([0, 103, 192]);
                let on = self.settings.accent == c;
                ui.painter().circle_filled(rect.center(), 10.0, Color32::from_rgb(col[0], col[1], col[2]));
                if c.is_none() {
                    // «Como Windows»: el acento del sistema con el logo encima.
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, "A", semibold(10.0), Color32::WHITE);
                }
                if on {
                    ui.painter().circle_stroke(rect.center(), 12.5, Stroke::new(2.0, pal.text));
                }
                if r.on_hover_text(tip).clicked() {
                    self.settings.accent = c;
                }
            };
            swatch(ui, None, "Como Windows");
            for c in ACCENTS {
                swatch(ui, Some(c), "");
            }
            let mut mine = self.settings.accent.unwrap_or(base.accent);
            if egui::widgets::color_picker::color_edit_button_srgb(ui, &mut mine).on_hover_text("Otro color").changed() {
                self.settings.accent = Some(mine);
            }
        });

        let can_glass = crate::win::window::has_backdrop();
        let glass_help = if can_glass { "Deja ver el escritorio detrás de la ventana, como Windows 11 y macOS" } else { "Necesita Windows 11 (22H2 o más nuevo)" };
        row(ui, "Transparencia", glass_help, |ui| {
            let acrylic = if self.settings.ui_style == UiStyle::Mac { "Liquid Glass" } else { "Acrylic" };
            for (b, name) in [(Backdrop::Off, "Ninguna"), (Backdrop::Mica, "Mica"), (Backdrop::Acrylic, acrylic)] {
                if ui.add_enabled(can_glass || b == Backdrop::Off, egui::Button::selectable(self.settings.backdrop == b, name)).clicked() {
                    self.settings.backdrop = b;
                }
            }
        });
        if can_glass && self.settings.backdrop != Backdrop::Off {
            row(ui, "Intensidad del cristal", "", |ui| {
                let mut g = self.settings.glass * 100.0;
                if ui.add(egui::Slider::new(&mut g, 0.0..=100.0).suffix(" %").step_by(5.0)).changed() {
                    self.settings.glass = g / 100.0;
                }
            });
        }

        row(ui, "Esquinas", "De cuadradas a muy redondeadas", |ui| {
            let mut k = self.settings.roundness * 100.0;
            if ui.add(egui::Slider::new(&mut k, 0.0..=200.0).suffix(" %").step_by(10.0)).changed() {
                self.settings.roundness = k / 100.0;
            }
        });

        row(ui, "Tamaño de la interfaz", "Letras, iconos y botones", |ui| {
            for (z, name) in [(0.9, "90 %"), (1.0, "100 %"), (1.1, "110 %"), (1.25, "125 %"), (1.5, "150 %")] {
                if ui.selectable_label((self.settings.ui_scale - z).abs() < 0.01, name).clicked() {
                    self.settings.ui_scale = z;
                }
            }
        });

        row(ui, "Filas alternas en la lista", "", |ui| {
            for (v, name) in [(None, "Según el estilo"), (Some(true), "Sí"), (Some(false), "No")] {
                if ui.selectable_label(self.settings.stripes == v, name).clicked() {
                    self.settings.stripes = v;
                }
            }
        });

        ui.add_space(12.0);
        if ui.button("Restablecer la apariencia").clicked() {
            let d = crate::settings::Settings::default();
            let s = &mut self.settings;
            (s.ui_style, s.accent, s.backdrop, s.glass, s.roundness, s.ui_scale, s.stripes) = (d.ui_style, d.accent, d.backdrop, d.glass, d.roundness, d.ui_scale, d.stripes);
        }

        let s = &self.settings;
        let changed = (s.ui_style, s.theme, s.accent, s.backdrop, s.stripes) != (before.ui_style, before.theme, before.accent, before.backdrop, before.stripes)
            || (s.glass, s.roundness, s.ui_scale) != (before.glass, before.roundness, before.ui_scale);
        if changed {
            self.apply_look();
            crate::win::material::configure(self.settings.material_icons, !self.settings.is_dark());
        }
        changed
    }
}

/// Una ventanita de muestra con los colores y formas de un estilo.
fn preview(p: &egui::Painter, rect: Rect, look: Look) {
    let pal = Palette::new(look);
    let r = CornerRadius::same(pal.r(8.0).min(12.0) as u8);
    p.rect_filled(rect, r, pal.bg);
    // Barra de arriba y lateral.
    let top = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 16.0));
    p.rect_filled(top, CornerRadius { nw: r.nw, ne: r.ne, sw: 0, se: 0 }, pal.toolbar);
    let side = Rect::from_min_max(pos2(rect.left(), top.bottom()), pos2(rect.left() + 46.0, rect.bottom()));
    p.rect_filled(side, CornerRadius { sw: r.sw, ..Default::default() }, pal.sidebar);
    for k in 0..4 {
        let it = Rect::from_min_size(pos2(side.left() + 4.0, side.top() + 5.0 + k as f32 * 15.0), vec2(38.0, 12.0));
        if k == 1 {
            super::ui::paint_side_bg(p, &pal, it, true, false);
        }
        p.rect_filled(Rect::from_min_size(it.min + vec2(7.0, 5.0), vec2(22.0, 2.5)), 1.0, if k == 1 { super::ui::side_fg(&pal, true) } else { pal.text3 });
    }
    // Filas, una seleccionada.
    for k in 0..5 {
        let row = Rect::from_min_size(pos2(side.right() + 4.0, top.bottom() + 5.0 + k as f32 * 14.0), vec2(rect.right() - side.right() - 8.0, 12.0));
        if k % 2 == 1 && pal.stripe != pal.bg {
            p.rect_filled(row, 0.0, pal.stripe);
        }
        let (_, fg) = pal.selection(true);
        if k == 2 {
            pal.paint_selection(p, row, true, None);
        }
        p.rect_filled(Rect::from_min_size(row.min + vec2(8.0, 4.5), vec2(48.0, 3.0)), 1.0, if k == 2 { fg } else { pal.text2 });
    }
    // Botón de acento abajo a la derecha.
    let b = Rect::from_min_size(pos2(rect.right() - 36.0, rect.bottom() - 14.0), vec2(30.0, 10.0));
    p.rect_filled(b, pal.pill(4.0, 10.0), pal.accent);
    p.rect_stroke(rect, r, Stroke::new(1.0, pal.sep), StrokeKind::Inside);
}
