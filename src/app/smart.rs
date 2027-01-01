//! Acciones contextuales: lo que tiene sentido para lo elegido y nada más. Imágenes (convertir,
//! redimensionar, comprimir, metadatos, comparar), comprimidos (ver dentro, extraer aquí o en una
//! carpeta, comprobar) y proyectos de código (terminal, editor, estado de Git y cambios). También la
//! ventana «Personalizar carpeta» (color, insignia, icono y fondo; ver `crate::identity`).

use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use egui::{self, Align2, Color32, RichText, Sense, TextureHandle, Ui, pos2, vec2};

use super::ui::{Palette, body, glyph_font, mac_button, semibold};
use super::undo::UndoOp;
use super::{Action, ExplorerApp, Msg, spawn};
use crate::identity::Style;
use crate::imgtools::Op;
use crate::win::devtools::GitStatus;
use crate::win::props::Meta;

/// Lo que hay elegido, visto desde las acciones contextuales.
#[derive(Clone, Debug, PartialEq)]
pub enum Smart {
    /// Solo imágenes (`n` de ellas; la primera).
    Images { n: usize, first: PathBuf },
    Archive(PathBuf),
    /// Una carpeta de proyecto (con su tipo, p. ej. «Rust») y si está en un repositorio Git.
    Project { dir: PathBuf, kind: &'static str, git: bool },
}

pub fn detect(sel: &[PathBuf], here: &Path) -> Option<Smart> {
    if crate::archive::is_inside(here) || crate::archive::split(here).is_some() {
        return None;
    }
    if !sel.is_empty() && sel.iter().all(|p| crate::imgtools::is_image(p) && !p.is_dir()) {
        return Some(Smart::Images { n: sel.len(), first: sel[0].clone() });
    }
    if sel.len() == 1 && crate::archive::is_archive_path(&sel[0]) && !crate::archive::is_vault(&sel[0]) && sel[0].is_file() {
        return Some(Smart::Archive(sel[0].clone()));
    }
    let dir = match sel {
        [] => here.to_path_buf(),
        [d] if d.is_dir() => d.clone(),
        _ => return None,
    };
    if !dir.is_dir() {
        return None;
    }
    let git = crate::win::devtools::git_root(&dir).is_some();
    let kind = crate::win::devtools::project_kind(&dir).or(git.then_some("Git"))?;
    Some(Smart::Project { dir, kind, git })
}

/// Lo deducido para cada selección. Se deduce en otro hilo: mirar el disco (si es carpeta, si hay
/// `.git`, qué archivos de proyecto tiene) en un disco USB dormido o una unidad de red puede
/// tardar segundos, y la ventana nunca debe esperar por eso.
enum Known {
    Pending,
    Done(Instant, Option<Smart>),
}

type Key = (Vec<PathBuf>, PathBuf);

static KNOWN: Mutex<Option<HashMap<Key, Known>>> = Mutex::new(None);
/// La selección de la pestaña activa (la última que pidió la barra de comandos).
static LAST: Mutex<Option<Key>> = Mutex::new(None);
/// Lo deducido se vuelve a mirar pasado este tiempo (p. ej. tras un `git init`).
const FRESH: Duration = Duration::from_secs(20);

fn lookup(key: Key, ctx: &egui::Context) -> Option<Smart> {
    let mut g = KNOWN.lock().unwrap();
    let map = g.get_or_insert_with(HashMap::new);
    match map.get(&key) {
        Some(Known::Done(at, s)) if at.elapsed() < FRESH => return s.clone(),
        Some(Known::Pending) => return None,
        Some(Known::Done(_, s)) => {
            // Caducado: se sigue enseñando lo de antes mientras se vuelve a mirar.
            let old = s.clone();
            map.insert(key.clone(), Known::Done(Instant::now(), old.clone()));
            refresh(key, ctx);
            return old;
        }
        None => {}
    }
    if map.len() > 256 {
        map.retain(|_, v| matches!(v, Known::Done(at, _) if at.elapsed() < FRESH));
    }
    map.insert(key.clone(), Known::Pending);
    drop(g);
    refresh(key, ctx);
    None
}

fn refresh(key: Key, ctx: &egui::Context) {
    let ctx = ctx.clone();
    spawn("acciones", move || {
        let s = detect(&key.0, &key.1);
        let changed = {
            let mut g = KNOWN.lock().unwrap();
            let map = g.get_or_insert_with(HashMap::new);
            let changed = !matches!(map.get(&key), Some(Known::Done(_, old)) if *old == s);
            map.insert(key, Known::Done(Instant::now(), s));
            changed
        };
        if changed {
            ctx.request_repaint();
        }
    });
}

/// Para la barra de comandos (cada fotograma). Nunca mira el disco aquí.
pub fn current(sel: &[PathBuf], here: &Path, ctx: &egui::Context) -> Option<Smart> {
    let key = (sel.to_vec(), here.to_path_buf());
    {
        let mut last = LAST.lock().unwrap();
        if last.as_ref() != Some(&key) {
            *last = Some(key.clone());
        }
    }
    lookup(key, ctx)
}

/// Para el menú de un elemento: si es parte de la selección, lo de la selección; si no, él solo.
pub fn for_item(path: &Path, ctx: &egui::Context) -> Option<Smart> {
    let last = LAST.lock().unwrap().clone();
    let key = match last {
        Some(k) if k.0.iter().any(|p| p == path) => k,
        _ => (vec![path.to_path_buf()], path.parent().unwrap_or(Path::new("")).to_path_buf()),
    };
    lookup(key, ctx)
}

/// Cuántas imágenes hay elegidas (para «Comparar», que necesita dos).
fn selected_images() -> Vec<PathBuf> {
    LAST.lock().unwrap().as_ref().map(|k| k.0.iter().filter(|p| crate::imgtools::is_image(p)).cloned().collect()).unwrap_or_default()
}

/// El editor de código instalado, buscado una sola vez (recorre las carpetas del PATH).
fn editor_name() -> Option<&'static str> {
    static E: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
    *E.get_or_init(|| crate::win::devtools::find_editor().map(|(_, n)| n))
}

fn row(ui: &mut Ui, glyph: char, text: &str) -> bool {
    let mut job = egui::text::LayoutJob::default();
    let weak = ui.visuals().weak_text_color();
    job.append(&glyph.to_string(), 0.0, egui::TextFormat { font_id: glyph_font(14.0), color: weak, valign: egui::Align::Center, ..Default::default() });
    job.append(text, 10.0, egui::TextFormat { font_id: body(13.0), color: ui.visuals().text_color(), valign: egui::Align::Center, ..Default::default() });
    let clicked = ui.add(egui::Button::new(job)).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// Las acciones de `s`, como filas de menú (en el menú contextual y en la barra de comandos).
pub fn menu_items(ui: &mut Ui, s: &Smart, out: &mut Vec<Action>) {
    match s {
        Smart::Images { n, first } => {
            if row(ui, '\u{E8AB}', "Convertir formato…") {
                out.push(Action::ImageTool(0));
            }
            if row(ui, '\u{E740}', "Redimensionar…") {
                out.push(Action::ImageTool(1));
            }
            if row(ui, '\u{E73F}', "Comprimir imagen…") {
                out.push(Action::ImageTool(2));
            }
            if *n == 1 && row(ui, '\u{E70F}', "Editar metadatos…") {
                out.push(Action::ImageMeta(first.clone()));
            }
            if *n == 2 && row(ui, '\u{E89F}', "Comparar imágenes") {
                out.push(Action::CompareImages);
            }
        }
        Smart::Archive(a) => {
            if row(ui, '\u{E721}', "Ver el contenido") {
                out.push(Action::Navigate(a.clone()));
            }
            if row(ui, '\u{E896}', "Extraer aquí") {
                out.push(Action::ExtractHere(a.clone()));
            }
            if row(ui, '\u{E8F4}', "Extraer en una carpeta") {
                out.push(Action::Extract(a.clone()));
            }
            if row(ui, '\u{E73E}', "Comprobar que está bien") {
                out.push(Action::VerifyArchive(a.clone()));
            }
        }
        Smart::Project { dir, git, .. } => {
            if row(ui, '\u{E756}', "Abrir terminal") {
                out.push(Action::Terminal(dir.clone()));
            }
            let editor = editor_name().map_or("Abrir en el editor".to_string(), |n| format!("Abrir en {n}"));
            if row(ui, '\u{E943}', &editor) {
                out.push(Action::OpenEditor(dir.clone()));
            }
            if *git {
                if row(ui, '\u{E8FD}', "Estado de Git…") {
                    out.push(Action::GitWindow(dir.clone(), 0));
                }
                if row(ui, '\u{E7C3}', "Ver los cambios…") {
                    out.push(Action::GitWindow(dir.clone(), 1));
                }
            }
        }
    }
}

/// Título y glifo del botón de la barra de comandos.
pub fn button_label(s: &Smart) -> (char, &'static str) {
    match s {
        Smart::Images { .. } => ('\u{EB9F}', "Imagen"),
        Smart::Archive(_) => ('\u{F012}', "Comprimido"),
        Smart::Project { .. } => ('\u{E943}', "Proyecto"),
    }
}

// ───────────────────────────── Ventanas ─────────────────────────────

pub struct ImgDlg {
    pub files: Vec<PathBuf>,
    /// 0 convertir, 1 redimensionar, 2 comprimir, 3 quitar metadatos.
    pub tool: u8,
    pub format: usize,
    pub quality: u8,
    pub by_percent: bool,
    pub percent: u32,
    pub w: String,
    pub h: String,
    pub max_side: u32,
    /// Tamaño de la primera imagen.
    pub size: Option<(u32, u32)>,
}

pub struct MetaDlg {
    pub file: PathBuf,
    pub orig: Meta,
    pub edit: Meta,
    pub writable: bool,
    pub error: Option<String>,
}

pub struct GitDlg {
    pub dir: PathBuf,
    pub tab: u8,
    pub status: Option<Result<GitStatus, String>>,
    pub diff: Option<Result<String, String>>,
}

pub struct IdentDlg {
    pub dir: PathBuf,
    pub style: Style,
    preview: Option<(String, TextureHandle)>,
    badges: Vec<Option<TextureHandle>>,
}

#[derive(Default)]
pub struct Dialogs {
    pub img: Option<ImgDlg>,
    pub meta: Option<MetaDlg>,
    pub git: Option<GitDlg>,
    pub ident: Option<IdentDlg>,
    /// El fondo de la carpeta que se está viendo (ruta de la imagen y su textura).
    pub bg: Option<(PathBuf, Option<TextureHandle>)>,
}

fn window(title: &str) -> egui::Window<'_> {
    egui::Window::new(title).title_bar(false).collapsible(false).resizable(false).anchor(Align2::CENTER_TOP, vec2(0.0, 80.0))
}

fn header(ui: &mut Ui, pal: &Palette, glyph: char, title: &str, sub: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(glyph.to_string()).font(glyph_font(24.0)).color(pal.accent));
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(semibold(14.0)).color(pal.text));
            if !sub.is_empty() {
                ui.label(RichText::new(sub).font(body(11.5)).color(pal.text2));
            }
        });
    });
    ui.add_space(8.0);
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string())
}

fn texture(ctx: &egui::Context, name: &str, size: [usize; 2], rgba: &[u8]) -> TextureHandle {
    ctx.load_texture(name, egui::ColorImage::from_rgba_premultiplied(size, rgba), egui::TextureOptions::LINEAR)
}

fn field(ui: &mut Ui, pal: &Palette, label: &str, v: &mut String, enabled: bool) {
    ui.horizontal(|ui| {
        ui.add_sized([96.0, 22.0], egui::Label::new(RichText::new(label).font(body(12.0)).color(pal.text2)));
        ui.add_enabled(enabled, egui::TextEdit::singleline(v).desired_width(300.0));
    });
}

impl ExplorerApp {
    /// Una ruta vacía (desde la paleta de órdenes) = la carpeta elegida o, si no, la actual.
    fn dir_or_here(&self, p: PathBuf) -> PathBuf {
        if !p.as_os_str().is_empty() {
            return p;
        }
        match self.tab().selected_paths().as_slice() {
            [d] if d.is_dir() => d.clone(),
            _ => self.tab().path.clone(),
        }
    }

    fn selected_images_or(&self, fallback: Option<&Path>) -> Vec<PathBuf> {
        let v: Vec<PathBuf> = self.tab().selected_paths().into_iter().filter(|p| crate::imgtools::is_image(p) && p.is_file()).collect();
        if v.is_empty() { fallback.map(|p| vec![p.to_path_buf()]).unwrap_or_default() } else { v }
    }

    pub(super) fn open_image_tool(&mut self, tool: u8) {
        let files = self.selected_images_or(None);
        if files.is_empty() {
            self.notify("Elige una o más imágenes", false);
            return;
        }
        let size = image::image_dimensions(&files[0]).ok();
        let (w, h) = size.map_or((String::new(), String::new()), |(w, h)| ((w / 2).max(1).to_string(), (h / 2).max(1).to_string()));
        self.smart.img = Some(ImgDlg { files, tool, format: 0, quality: 85, by_percent: true, percent: 50, w, h, max_side: 1920, size });
    }

    pub(super) fn open_image_meta(&mut self, file: PathBuf) {
        match crate::win::props::read(&file) {
            Ok(m) => {
                let writable = crate::win::props::writable(&file);
                self.smart.meta = Some(MetaDlg { file, orig: m.clone(), edit: m, writable, error: None });
            }
            Err(e) => self.notify(format!("No se pudieron leer los metadatos: {e}"), true),
        }
    }

    pub(super) fn compare_images(&mut self) {
        if selected_images().len() == 2 && self.look_pair().is_some() {
            self.quicklook = true;
        } else {
            self.notify("Elige justo dos imágenes para compararlas", false);
        }
    }

    pub(super) fn extract_here(&mut self, a: PathBuf) {
        let tx = self.tx.clone();
        self.notify(format!("Extrayendo «{}» aquí…", name_of(&a)), false);
        spawn("extraer aquí", move || {
            let r = crate::archive::extract_here(&a, &Default::default());
            let _ = tx.send(Msg::ExtractedHere(a, r));
        });
    }

    pub(super) fn extracted_here(&mut self, a: PathBuf, r: Result<Vec<PathBuf>, String>) {
        match r {
            Ok(items) => {
                self.notify(format!("{} elemento(s) extraídos junto a «{}» · Ctrl+Z lo deshace", items.len(), name_of(&a)), false);
                let op = UndoOp::ExtractedItems { items: vec![a], dest: items };
                self.select_after(&op.result_paths(true));
                self.record(op);
            }
            Err(e) => self.notify(format!("No se pudo extraer: {e}"), true),
        }
    }

    pub(super) fn verify_archive(&mut self, a: PathBuf) {
        let tx = self.tx.clone();
        self.notify(format!("Comprobando «{}»…", name_of(&a)), false);
        spawn("comprobar", move || {
            let r = crate::archive::verify(&a, &Default::default());
            let _ = tx.send(Msg::Verified(a, r));
        });
    }

    pub(super) fn verified(&mut self, a: PathBuf, r: Result<(usize, u64), String>) {
        match r {
            Ok((n, bytes)) => self.notify(format!("«{}» está bien: {n} archivo(s), {} leídos sin errores", name_of(&a), crate::core::format::size_human(bytes)), false),
            Err(e) => self.notify(format!("«{}» tiene errores: {e}", name_of(&a)), true),
        }
    }

    pub(super) fn open_editor(&mut self, p: PathBuf) {
        let p = self.dir_or_here(p);
        match crate::win::devtools::open_in_editor(&p) {
            Ok(name) => self.notify(format!("Abriendo «{}» en {name}", name_of(&p)), false),
            Err(e) => self.notify(e, true),
        }
    }

    pub(super) fn open_git(&mut self, dir: PathBuf, tab: u8) {
        let dir = self.dir_or_here(dir);
        self.smart.git = Some(GitDlg { dir: dir.clone(), tab, status: None, diff: None });
        self.load_git(dir);
    }

    fn load_git(&self, dir: PathBuf) {
        let tx = self.tx.clone();
        spawn("git", move || {
            let _ = tx.send(Msg::Git(dir.clone(), crate::win::devtools::status(&dir), crate::win::devtools::diff(&dir)));
        });
    }

    pub(super) fn git_loaded(&mut self, dir: PathBuf, st: Result<GitStatus, String>, diff: Result<String, String>) {
        if let Some(g) = self.smart.git.as_mut().filter(|g| g.dir == dir) {
            g.status = Some(st);
            g.diff = Some(diff);
        }
    }

    pub(super) fn open_identity(&mut self, dir: PathBuf) {
        let dir = self.dir_or_here(dir);
        if self.tab().is_search() || !dir.is_dir() || crate::archive::split(&dir).is_some() {
            self.notify("Elige una carpeta para personalizarla", false);
            return;
        }
        let style = crate::identity::get(&dir).unwrap_or_default();
        self.smart.ident = Some(IdentDlg { dir, style, preview: None, badges: Vec::new() });
    }

    pub(super) fn images_done(&mut self, done: Vec<(PathBuf, PathBuf)>, errors: Vec<String>) {
        let n = done.len();
        if !done.is_empty() {
            let op = UndoOp::Copied(done);
            self.select_after(&op.result_paths(true));
            self.record(op);
        }
        let err = match errors.len() {
            0 => String::new(),
            1 => format!(" · {}", errors[0]),
            k => format!(" · {k} no se pudieron"),
        };
        self.notify(format!("{n} imagen(es) nueva(s) junto a las originales · Ctrl+Z lo deshace{err}"), !errors.is_empty());
    }

    /// Hay una ventana de herramientas abierta: los atajos de la lista no deben actuar debajo.
    pub(super) fn modal_tool_open(&self) -> bool {
        let d = &self.smart;
        d.img.is_some() || d.meta.is_some() || d.git.is_some() || d.ident.is_some() || self.organize.is_some() || self.vault_new.is_some() || self.rules_dlg.is_some() || self.versions.is_some()
    }

    /// Todas las ventanas de este módulo (una vez por fotograma).
    pub(super) fn smart_windows(&mut self, ctx: &egui::Context) {
        self.image_window(ctx);
        self.meta_window(ctx);
        self.git_window(ctx);
        self.identity_window(ctx);
    }

    fn image_window(&mut self, ctx: &egui::Context) {
        let Some(d) = self.smart.img.as_mut() else { return };
        let pal = self.pal.clone();
        let (mut go, mut close) = (false, false);
        window("Imagen").show(ctx, |ui| {
            ui.set_width(440.0);
            let what = if d.files.len() == 1 {
                let s = d.size.map_or(String::new(), |(w, h)| format!(" · {w} × {h}"));
                format!("«{}»{s}", name_of(&d.files[0]))
            } else {
                format!("{} imágenes", d.files.len())
            };
            header(ui, &pal, '\u{EB9F}', &what, "Se crea una imagen nueva junto a cada original; el original no se toca.");
            ui.horizontal(|ui| {
                for (k, n) in ["Convertir", "Redimensionar", "Comprimir", "Quitar metadatos"].iter().enumerate() {
                    ui.selectable_value(&mut d.tool, k as u8, *n);
                }
            });
            ui.add_space(8.0);
            egui::Frame::new().fill(pal.preview_bg).corner_radius(6).inner_margin(10.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().slider_width = 250.0;
                match d.tool {
                    0 => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Formato").font(body(12.0)).color(pal.text2));
                            for (k, (_, n)) in crate::imgtools::TARGETS.iter().enumerate() {
                                ui.selectable_value(&mut d.format, k, *n);
                            }
                        });
                        if crate::imgtools::TARGETS[d.format].0 == "jpg" {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Calidad").font(body(12.0)).color(pal.text2));
                                ui.add(egui::Slider::new(&mut d.quality, 40..=100).suffix(" %"));
                            });
                        }
                        let note = match crate::imgtools::TARGETS[d.format].0 {
                            "jpg" => "JPG no tiene transparencia: lo transparente queda en blanco.",
                            "webp" => "WebP sin pérdida: misma calidad, normalmente más ligero que PNG.",
                            "gif" => "GIF solo tiene 256 colores.",
                            _ => "",
                        };
                        if !note.is_empty() {
                            ui.label(RichText::new(note).font(body(11.0)).color(pal.text3));
                        }
                    }
                    1 => {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut d.by_percent, true, "Porcentaje");
                            ui.selectable_value(&mut d.by_percent, false, "Tamaño máximo");
                        });
                        ui.add_space(4.0);
                        if d.by_percent {
                            ui.add(egui::Slider::new(&mut d.percent, 5..=400).suffix(" %"));
                        } else {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut d.w).desired_width(70.0));
                                ui.label("×");
                                ui.add(egui::TextEdit::singleline(&mut d.h).desired_width(70.0));
                                ui.label(RichText::new("px (mantiene la proporción)").font(body(11.5)).color(pal.text3));
                            });
                        }
                        if let Some((iw, ih)) = d.size {
                            let (nw, nh) = if d.by_percent {
                                ((iw * d.percent / 100).max(1), (ih * d.percent / 100).max(1))
                            } else {
                                crate::imgtools::fit(iw, ih, d.w.trim().parse().unwrap_or(0), d.h.trim().parse().unwrap_or(0))
                            };
                            let more = if d.files.len() > 1 { " (la primera)" } else { "" };
                            ui.label(RichText::new(format!("Quedará de {nw} × {nh}{more}")).font(body(11.5)).color(pal.text2));
                        }
                    }
                    2 => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Calidad").font(body(12.0)).color(pal.text2));
                            ui.add(egui::Slider::new(&mut d.quality, 30..=95).suffix(" %"));
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Lado mayor").font(body(12.0)).color(pal.text2));
                            for (v, n) in [(0u32, "Igual"), (3840, "3840"), (2560, "2560"), (1920, "1920"), (1280, "1280")] {
                                ui.selectable_value(&mut d.max_side, v, n);
                            }
                        });
                        ui.label(RichText::new("Se guarda como JPG. 75–85 % suele verse igual y pesar mucho menos.").font(body(11.0)).color(pal.text3));
                    }
                    _ => {
                        ui.label(RichText::new("Quita los datos de la cámara, la ubicación GPS, el programa con el que se hizo y los comentarios. La imagen no se vuelve a comprimir: se ve exactamente igual.").font(body(12.0)).color(pal.text2));
                    }
                }
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mac_button(ui, &pal, "Crear", true).clicked() {
                        go = true;
                    }
                    if mac_button(ui, &pal, "Cancelar", false).clicked() {
                        close = true;
                    }
                });
            });
            let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
            go |= enter;
            close |= esc;
        });
        if close {
            self.smart.img = None;
        } else if go {
            let d = self.smart.img.take().unwrap();
            let op = match d.tool {
                0 => Op::Convert { ext: crate::imgtools::TARGETS[d.format].0.to_string(), quality: d.quality },
                1 if d.by_percent => Op::Resize { w: 0, h: 0, percent: Some(d.percent) },
                1 => {
                    let (w, h) = (d.w.trim().parse().unwrap_or(0), d.h.trim().parse().unwrap_or(0));
                    if w == 0 && h == 0 {
                        self.notify("Escribe el ancho, el alto o los dos", true);
                        self.smart.img = Some(d);
                        return;
                    }
                    Op::Resize { w, h, percent: None }
                }
                2 => Op::Compress { quality: d.quality, max_side: (d.max_side > 0).then_some(d.max_side) },
                _ => Op::StripMetadata,
            };
            self.notify(format!("Procesando {} imagen(es)…", d.files.len()), false);
            let tx = self.tx.clone();
            spawn("imagenes", move || {
                let (mut done, mut errors) = (Vec::new(), Vec::new());
                for f in &d.files {
                    match crate::imgtools::apply(f, &op) {
                        Ok(out) => done.push((f.clone(), out)),
                        Err(e) => errors.push(format!("{}: {e}", name_of(f))),
                    }
                }
                let _ = tx.send(Msg::ImagesDone(done, errors));
            });
        }
    }

    fn meta_window(&mut self, ctx: &egui::Context) {
        let Some(d) = self.smart.meta.as_mut() else { return };
        let pal = self.pal.clone();
        let (mut save, mut close, mut strip) = (false, false, false);
        window("Metadatos").show(ctx, |ui| {
            ui.set_width(440.0);
            let sub = if d.writable { "Lo que Windows y otros programas ven de este archivo." } else { "Este formato no deja guardar metadatos (solo verlos)." };
            header(ui, &pal, '\u{E70F}', &format!("Metadatos de «{}»", name_of(&d.file)), sub);
            let w = d.writable;
            field(ui, &pal, "Título", &mut d.edit.title, w);
            field(ui, &pal, "Asunto", &mut d.edit.subject, w);
            field(ui, &pal, "Autores", &mut d.edit.authors, w);
            field(ui, &pal, "Etiquetas", &mut d.edit.keywords, w);
            field(ui, &pal, "Comentarios", &mut d.edit.comment, w);
            ui.horizontal(|ui| {
                ui.add_sized([96.0, 22.0], egui::Label::new(RichText::new("Clasificación").font(body(12.0)).color(pal.text2)));
                for k in 1..=5u8 {
                    let on = d.edit.stars >= k;
                    let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), if w { Sense::click() } else { Sense::hover() });
                    let c = if on { Color32::from_rgb(255, 184, 0) } else { pal.text3 };
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, if on { '\u{E735}' } else { '\u{E734}' }, glyph_font(15.0), c);
                    if resp.clicked() {
                        d.edit.stars = if d.edit.stars == k { 0 } else { k };
                    }
                }
            });
            if let Some(e) = &d.error {
                ui.label(RichText::new(e).font(body(11.5)).color(pal.red));
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Quitar todos los metadatos…").on_hover_text("Crea una copia sin datos de cámara, GPS ni comentarios").clicked() {
                    strip = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if w && mac_button(ui, &pal, "Guardar", true).clicked() {
                        save = true;
                    }
                    if mac_button(ui, &pal, if w { "Cancelar" } else { "Cerrar" }, false).clicked() {
                        close = true;
                    }
                });
            });
            close |= ui.input(|i| i.key_pressed(egui::Key::Escape));
        });
        if strip {
            let f = self.smart.meta.take().unwrap().file;
            self.smart.img = Some(ImgDlg { files: vec![f.clone()], tool: 3, format: 0, quality: 85, by_percent: true, percent: 50, w: String::new(), h: String::new(), max_side: 1920, size: image::image_dimensions(&f).ok() });
        } else if close {
            self.smart.meta = None;
        } else if save {
            let d = self.smart.meta.as_mut().unwrap();
            match crate::win::props::write(&d.file, &d.orig, &d.edit) {
                Ok(()) => {
                    let name = name_of(&d.file);
                    self.smart.meta = None;
                    self.notify(format!("Metadatos guardados en «{name}»"), false);
                }
                Err(e) => d.error = Some(e),
            }
        }
    }

    fn git_window(&mut self, ctx: &egui::Context) {
        let Some(g) = self.smart.git.as_mut() else { return };
        let pal = self.pal.clone();
        let mut out: Vec<Action> = Vec::new();
        let (mut close, mut reload) = (false, false);
        egui::Window::new("Git")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 70.0))
            .show(ctx, |ui| {
                let root = g.status.as_ref().and_then(|s| s.as_ref().ok()).map_or(g.dir.clone(), |s| s.root.clone());
                let sub = match g.status.as_ref() {
                    None => "Preguntando a Git…".to_string(),
                    Some(Err(e)) => e.clone(),
                    Some(Ok(s)) => {
                        let mut t = format!("Rama {}", s.branch);
                        if s.ahead > 0 || s.behind > 0 {
                            t += &format!(" · {} por subir, {} por bajar", s.ahead, s.behind);
                        }
                        if !s.last_commit.is_empty() {
                            t += &format!(" · último: {}", s.last_commit);
                        }
                        t
                    }
                };
                header(ui, &pal, '\u{E943}', &format!("«{}»", name_of(&root)), &sub);
                ui.horizontal(|ui| {
                    let n = g.status.as_ref().and_then(|s| s.as_ref().ok()).map_or(0, |s| s.files.len());
                    ui.selectable_value(&mut g.tab, 0, format!("Archivos cambiados ({n})"));
                    ui.selectable_value(&mut g.tab, 1, "Cambios");
                });
                ui.add_space(6.0);
                ui.set_width(640.0);
                let h = (ctx.content_rect().height() - 300.0).clamp(160.0, 420.0);
                egui::Frame::new().fill(pal.preview_bg).corner_radius(6).inner_margin(8.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::both().max_height(h).min_scrolled_height(h).auto_shrink([false, false]).show(ui, |ui| match g.tab {
                        0 => match g.status.as_ref() {
                            Some(Ok(s)) if s.files.is_empty() => {
                                ui.label(RichText::new("Nada que subir: todo está guardado en Git.").font(body(12.5)).color(pal.text2));
                            }
                            Some(Ok(s)) => {
                                for (code, file) in &s.files {
                                    let (label, color) = match code.trim() {
                                        "??" => ("nuevo", Color32::from_rgb(52, 199, 89)),
                                        c if c.contains('A') => ("añadido", Color32::from_rgb(52, 199, 89)),
                                        c if c.contains('D') => ("borrado", pal.red),
                                        c if c.contains('R') => ("renombrado", Color32::from_rgb(10, 132, 255)),
                                        c if c.contains('U') => ("en conflicto", pal.red),
                                        _ => ("cambiado", Color32::from_rgb(255, 159, 10)),
                                    };
                                    ui.horizontal(|ui| {
                                        ui.add_sized([84.0, 18.0], egui::Label::new(RichText::new(label).font(body(11.5)).color(color)));
                                        let full = s.root.join(file.replace('/', "\\"));
                                        let r = ui.add(egui::Label::new(RichText::new(file).font(body(12.5)).color(pal.text)).sense(Sense::click()));
                                        if r.on_hover_text("Mostrar en la carpeta").clicked()
                                            && let (Some(dir), Some(name)) = (full.parent(), full.file_name())
                                        {
                                            out.push(Action::NavigateSelect(dir.to_path_buf(), name.to_string_lossy().into_owned()));
                                        }
                                    });
                                }
                            }
                            Some(Err(e)) => {
                                ui.label(RichText::new(e).font(body(12.5)).color(pal.red));
                            }
                            None => {
                                ui.spinner();
                            }
                        },
                        _ => match g.diff.as_ref() {
                            Some(Ok(d)) if d.trim().is_empty() => {
                                ui.label(RichText::new("No hay cambios.").font(body(12.5)).color(pal.text2));
                            }
                            Some(Ok(d)) => {
                                let mono = egui::FontId::monospace(12.0);
                                for line in d.lines() {
                                    let c = if line.starts_with("+++") || line.starts_with("---") || line.starts_with("diff ") {
                                        pal.text
                                    } else if line.starts_with('+') {
                                        Color32::from_rgb(52, 199, 89)
                                    } else if line.starts_with('-') {
                                        pal.red
                                    } else if line.starts_with("@@") {
                                        Color32::from_rgb(10, 132, 255)
                                    } else {
                                        pal.text2
                                    };
                                    ui.label(RichText::new(line).font(mono.clone()).color(c));
                                }
                            }
                            Some(Err(e)) => {
                                ui.label(RichText::new(e).font(body(12.5)).color(pal.red));
                            }
                            None => {
                                ui.spinner();
                            }
                        },
                    });
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Abrir terminal").clicked() {
                        out.push(Action::Terminal(root.clone()));
                    }
                    if ui.button("Abrir en el editor").clicked() {
                        out.push(Action::OpenEditor(root.clone()));
                    }
                    if ui.button("Actualizar").clicked() {
                        reload = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mac_button(ui, &pal, "Cerrar", true).clicked() {
                            close = true;
                        }
                    });
                });
                close |= ui.input(|i| i.key_pressed(egui::Key::Escape));
            });
        if reload {
            let g = self.smart.git.as_mut().unwrap();
            g.status = None;
            g.diff = None;
            let dir = g.dir.clone();
            self.load_git(dir);
        }
        if close || out.iter().any(|a| matches!(a, Action::NavigateSelect(..))) {
            self.smart.git = None;
        }
        for a in out {
            self.apply(a);
        }
    }

    fn identity_window(&mut self, ctx: &egui::Context) {
        let Some(d) = self.smart.ident.as_mut() else { return };
        let pal = self.pal.clone();
        let hwnd = self.hwnd;
        // La vista previa se vuelve a dibujar solo si cambia el estilo.
        let spec = d.style.spec().unwrap_or_else(|| format!("c={:02x}{:02x}{:02x}|", crate::identity::DEFAULT_FOLDER[0], crate::identity::DEFAULT_FOLDER[1], crate::identity::DEFAULT_FOLDER[2]));
        if d.preview.as_ref().is_none_or(|(s, _)| *s != spec)
            && let Some((size, rgba)) = crate::identity::render(&spec, 192)
        {
            d.preview = Some((spec.clone(), texture(ctx, "carpeta-vista", size, &rgba)));
        }
        if d.badges.is_empty() {
            d.badges = crate::identity::BADGES
                .iter()
                .map(|(n, _)| crate::win::material::svg_named(n).and_then(|svg| crate::win::material::rasterize(svg, 48, 1.0)).map(|(s, px)| texture(ctx, &format!("insignia-{n}"), s, &px)))
                .collect();
        }
        let (mut apply, mut close) = (false, false);
        window("Personalizar carpeta").show(ctx, |ui| {
            ui.set_width(470.0);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(96.0, 96.0), Sense::hover());
                if let Some((_, t)) = &d.preview {
                    ui.painter().image(t.id(), r, egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                ui.vertical(|ui| {
                    ui.add_space(18.0);
                    ui.label(RichText::new(format!("Personalizar «{}»", name_of(&d.dir))).font(semibold(14.0)).color(pal.text));
                    ui.label(RichText::new("Color, insignia, icono y fondo propios. Lo guarda Lince: no toca la carpeta ni su desktop.ini.").font(body(11.5)).color(pal.text2));
                });
            });
            ui.add_space(6.0);
            let swatches = |ui: &mut Ui, cur: &mut Option<[u8; 3]>, id: &str| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                    ui.painter().circle_stroke(r.center(), 9.0, egui::Stroke::new(1.5, pal.text3));
                    ui.painter().line_segment([r.center() + vec2(-6.0, 6.0), r.center() + vec2(6.0, -6.0)], egui::Stroke::new(1.5, pal.text3));
                    if cur.is_none() {
                        ui.painter().circle_stroke(r.center(), 11.5, egui::Stroke::new(2.0, pal.accent));
                    }
                    if resp.on_hover_text("Ninguno").clicked() {
                        *cur = None;
                    }
                    for (n, rgb) in crate::identity::COLORS {
                        let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                        ui.painter().circle_filled(r.center(), 9.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                        if *cur == Some(*rgb) {
                            ui.painter().circle_stroke(r.center(), 11.5, egui::Stroke::new(2.0, pal.accent));
                        }
                        if resp.on_hover_text(*n).clicked() {
                            *cur = Some(*rgb);
                        }
                    }
                    let _ = id;
                });
            };
            let section = |ui: &mut Ui, t: &str| {
                ui.add_space(8.0);
                ui.label(RichText::new(t).font(semibold(12.0)).color(pal.text2));
                ui.add_space(2.0);
            };
            section(ui, "Color");
            swatches(ui, &mut d.style.color, "color");
            section(ui, "Insignia");
            egui::Frame::new().fill(pal.preview_bg).corner_radius(6).inner_margin(6.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                    let (r, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                    if d.style.badge.is_none() {
                        ui.painter().rect_filled(r, 5.0, pal.accent.gamma_multiply(0.25));
                    }
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{E711}', glyph_font(12.0), pal.text3);
                    if resp.on_hover_text("Sin insignia").clicked() {
                        d.style.badge = None;
                    }
                    for (k, (name, label)) in crate::identity::BADGES.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                        let on = d.style.badge.as_deref() == Some(*name);
                        if on {
                            ui.painter().rect_filled(r, 5.0, pal.accent.gamma_multiply(0.25));
                        } else if resp.hovered() {
                            ui.painter().rect_filled(r, 5.0, pal.control_hover);
                        }
                        if let Some(Some(t)) = d.badges.get(k) {
                            ui.painter().image(t.id(), r.shrink(5.0), egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        if resp.on_hover_text(*label).clicked() {
                            d.style.badge = Some(name.to_string());
                        }
                    }
                });
            });
            section(ui, "Icono propio");
            ui.horizontal(|ui| {
                let txt = d.style.icon.as_ref().map_or("Ninguno (carpeta de color)".to_string(), |p| name_of(p));
                ui.label(RichText::new(txt).font(body(12.0)).color(pal.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if d.style.icon.is_some() && ui.button("Quitar").clicked() {
                        d.style.icon = None;
                    }
                    if ui.button("Elegir imagen…").clicked()
                        && let Some(p) = crate::win::shell::pick_image(hwnd, "Icono para la carpeta")
                    {
                        d.style.icon = Some(p);
                    }
                });
            });
            section(ui, "Fondo al abrirla");
            swatches(ui, &mut d.style.bg_color, "fondo");
            ui.horizontal(|ui| {
                let txt = d.style.bg_image.as_ref().map_or("Sin imagen de fondo".to_string(), |p| name_of(p));
                ui.label(RichText::new(txt).font(body(12.0)).color(pal.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if d.style.bg_image.is_some() && ui.button("Quitar").clicked() {
                        d.style.bg_image = None;
                    }
                    if ui.button("Elegir imagen…").clicked()
                        && let Some(p) = crate::win::shell::pick_image(hwnd, "Imagen de fondo para la carpeta")
                    {
                        d.style.bg_image = Some(p);
                    }
                });
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(!d.style.is_empty(), egui::Button::new("Restablecer")).clicked() {
                    d.style = Style::default();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if mac_button(ui, &pal, "Aplicar", true).clicked() {
                        apply = true;
                    }
                    if mac_button(ui, &pal, "Cancelar", false).clicked() {
                        close = true;
                    }
                });
            });
            let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
            apply |= enter;
            close |= esc;
        });
        if close {
            self.smart.ident = None;
        } else if apply {
            let d = self.smart.ident.take().unwrap();
            let empty = d.style.is_empty();
            crate::identity::set(&d.dir, d.style);
            self.smart.bg = None;
            self.notify(if empty { format!("«{}» vuelve a ser una carpeta normal", name_of(&d.dir)) } else { format!("«{}» personalizada", name_of(&d.dir)) }, false);
        }
    }

    /// El fondo propio de la carpeta que se ve (color suave o imagen desvaída), detrás de la lista.
    pub(super) fn paint_folder_background(&mut self, ui: &Ui) -> bool {
        let t = self.tab();
        if t.is_search() {
            return false;
        }
        let Some(st) = crate::identity::get(&t.path).filter(Style::has_background) else { return false };
        let rect = ui.max_rect();
        let p = ui.painter();
        if let Some([r, g, b]) = st.bg_color {
            p.rect_filled(rect, 0.0, Color32::from_rgb(r, g, b).gamma_multiply(if self.pal.dark { 0.16 } else { 0.12 }));
        }
        if let Some(img) = &st.bg_image {
            if self.smart.bg.as_ref().is_none_or(|(p, _)| p != img) {
                let tex = image::open(img).ok().map(|i| {
                    let i = i.thumbnail(1920, 1920).to_rgba8();
                    let size = [i.width() as usize, i.height() as usize];
                    ui.ctx().load_texture("fondo-carpeta", egui::ColorImage::from_rgba_unmultiplied(size, i.as_raw()), egui::TextureOptions::LINEAR)
                });
                self.smart.bg = Some((img.clone(), tex));
            }
            if let Some((_, Some(tex))) = &self.smart.bg {
                // Cubre todo el panel (recortando lo que sobre), muy suave para que se lea la lista.
                let sz = tex.resolution_vec2();
                let k = (rect.width() / sz.x).max(rect.height() / sz.y);
                let shown = vec2(rect.width() / (sz.x * k), rect.height() / (sz.y * k));
                let uv = egui::Rect::from_center_size(pos2(0.5, 0.5), shown);
                ui.painter().image(tex.id(), rect, uv, Color32::from_white_alpha(if self.pal.dark { 40 } else { 52 }));
            }
        }
        true
    }
}
