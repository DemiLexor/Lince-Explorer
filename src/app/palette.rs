//! Paleta de comandos (Ctrl+P, Ctrl+Mayús+P, F1), con el aspecto de Spotlight: una sola caja
//! donde escribir para lanzar una orden, saltar a un favorito, una unidad o una carpeta reciente,
//! o abrir cualquier archivo del índice. Todo con el teclado: ↑ ↓ para elegir, Intro para abrir,
//! Ctrl+Intro para mostrar en su carpeta.

use std::path::PathBuf;
use std::time::Duration;

use egui::{self, Align2, Color32, Id, Key, Margin, Modifiers, Rect, Sense, pos2, vec2};

use super::ui::{BIG, body, galley_trunc, semibold};
use super::{Action, ExplorerApp, Msg, icon_lookup};
use crate::core::query::Matcher;
use crate::settings::{Theme, ViewMode};
use crate::win::icons::{IconKey, IconSize};

#[derive(Default)]
pub struct CommandPalette {
    pub query: String,
    pub sel: usize,
    pub first: bool,
    /// Archivos del índice para `files_for`.
    pub files: Vec<PathBuf>,
    pub files_for: String,
    pub searching: bool,
}

#[derive(Clone)]
enum Entry {
    Cmd { name: &'static str, keys: String, action: Action },
    Place { name: String, path: PathBuf, kind: &'static str },
    File(PathBuf),
}

/// Puntuación de `query` contra `text`: todas sus letras en orden; más si están juntas, al
/// principio o al principio de una palabra. `None` si no casa.
pub fn fuzzy(query: &str, text: &str) -> Option<i32> {
    let q: Vec<char> = query.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    if q.is_empty() {
        return Some(0);
    }
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let mut score = 0;
    let mut qi = 0;
    let mut prev: Option<usize> = None;
    for (i, &c) in t.iter().enumerate() {
        if qi < q.len() && c == q[qi] {
            score += 1;
            if prev == Some(i.wrapping_sub(1)) {
                score += 4;
            }
            if i == 0 || !t[i - 1].is_alphanumeric() {
                score += 6;
            }
            prev = Some(i);
            qi += 1;
        }
    }
    if qi < q.len() {
        return None;
    }
    if text.to_lowercase().contains(&query.to_lowercase()) {
        score += 20;
    }
    Some(score * 100 / (t.len() as i32 + 8))
}

fn commands() -> Vec<(&'static str, &'static str, Action)> {
    vec![
        ("Configuración", "settings", Action::Settings),
        ("Salir del todo (no quedarse en segundo plano)", "quit", Action::Quit),
        ("Conectarse a un servidor de la red", "connect", Action::ConnectServer),
        ("Nueva pestaña", "new_tab", Action::NewTab),
        ("Nueva carpeta", "new_folder", Action::NewFolder),
        ("Ver como iconos", "view_icons", Action::SetView(ViewMode::Icons)),
        ("Ver como lista", "view_list", Action::SetView(ViewMode::List)),
        ("Ver como columnas", "view_columns", Action::SetView(ViewMode::Columns)),
        ("Ver como galería", "view_gallery", Action::SetView(ViewMode::Gallery)),
        ("Mostrar u ocultar la barra lateral", "sidebar", Action::ToggleSidebar),
        ("Mostrar u ocultar el panel de vista previa", "preview", Action::TogglePreview),
        ("Mostrar u ocultar los elementos ocultos", "hidden", Action::ToggleHidden),
        ("Vista doble (dos paneles)", "split", Action::ToggleSplit),
        ("Comparar los dos lados", "compare", Action::Compare),
        ("Sincronizar los dos lados…", "sync", Action::SyncSides),
        ("Copiar al otro lado", "copy_other", Action::ToOtherSide(false)),
        ("Mover al otro lado", "move_other", Action::ToOtherSide(true)),
        ("Cambiar de panel", "switch_pane", Action::SwitchPane),
        ("Comprimir la selección en ZIP", "", Action::Compress),
        ("Comprimir… (ZIP o 7z, con contraseña)", "", Action::CompressDialog),
        ("Calcular tamaños de carpetas", "sizes", Action::FolderSizes),
        ("Mapa de uso del disco", "disk_map", Action::DiskMapHere),
        ("Buscar archivos duplicados", "", Action::FindDuplicatesHere),
        ("Recibir archivos del teléfono (red local)", "", Action::PhoneReceive),
        ("Enviar la selección al teléfono", "", Action::SendToPhone(Vec::new())),
        ("Deshacer", "undo", Action::Undo),
        ("Rehacer", "redo", Action::Redo),
        ("Ir a la carpeta…", "goto", Action::GoTo),
        ("Buscar", "search", Action::FocusSearch),
        ("Búsqueda avanzada (filtros)", "adv_search", Action::AdvancedSearch),
        ("Guardar esta búsqueda", "", Action::SaveSearch),
        ("Actualizar", "refresh", Action::Refresh),
        ("Subir a la carpeta superior", "up", Action::Up),
        ("Atrás", "back", Action::Back),
        ("Adelante", "forward", Action::Forward),
        ("Abrir terminal aquí", "", Action::TerminalHere),
        ("Copiar ruta", "copy_path", Action::CopyPath),
        ("Cambiar nombre", "rename", Action::StartRename),
        ("Mover a la Papelera", "recycle", Action::Recycle),
        ("Más opciones de Windows…", "shell_menu", Action::ShellMenu(Vec::new())),
        ("Apariencia clara", "", Action::SetTheme(Theme::Light)),
        ("Apariencia oscura", "", Action::SetTheme(Theme::Dark)),
        ("Apariencia como Windows", "", Action::SetTheme(Theme::System)),
        ("Cerrar pestaña", "close_tab", Action::CloseActiveTab),
        ("Añadir la selección al estante", "shelf_add", Action::ShelfAdd(Vec::new())),
        ("Mostrar u ocultar el estante", "", Action::ShelfToggle),
        ("Copiar aquí lo del estante", "", Action::ShelfDrop(false)),
        ("Mover aquí lo del estante", "", Action::ShelfDrop(true)),
        ("Reglas automáticas (ordenar carpetas solas)…", "", Action::Rules),
        ("Versiones anteriores del archivo seleccionado…", "", Action::Versions(std::path::PathBuf::new())),
        ("Nueva bóveda cifrada…", "", Action::NewVault),
        ("Organizar la carpeta por tipo de archivo…", "", Action::Organize),
        ("Cerrar la bóveda", "", Action::LockVault(std::path::PathBuf::new())),
        ("Personalizar carpeta (color, insignia, icono, fondo)…", "", Action::CustomizeFolder(std::path::PathBuf::new())),
        ("Convertir formato de imagen…", "", Action::ImageTool(0)),
        ("Redimensionar imágenes…", "", Action::ImageTool(1)),
        ("Comprimir imágenes…", "", Action::ImageTool(2)),
        ("Quitar los metadatos de las imágenes…", "", Action::ImageTool(3)),
        ("Comparar las dos imágenes elegidas", "", Action::CompareImages),
        ("Abrir la carpeta en el editor de código", "", Action::OpenEditor(std::path::PathBuf::new())),
        ("Estado de Git…", "", Action::GitWindow(std::path::PathBuf::new(), 0)),
        ("Ver los cambios de Git…", "", Action::GitWindow(std::path::PathBuf::new(), 1)),
    ]
}

impl ExplorerApp {
    pub(super) fn open_palette(&mut self, query: &str) {
        self.palette = Some(CommandPalette { query: query.to_string(), first: true, ..Default::default() });
    }

    fn palette_entries(&self, p: &CommandPalette) -> Vec<Entry> {
        let q = p.query.trim();
        // «>» delante: solo órdenes, como en VS Code.
        let (only_cmds, q) = match q.strip_prefix('>') {
            Some(r) => (true, r.trim()),
            None => (false, q),
        };
        let mut scored: Vec<(i32, Entry)> = Vec::new();
        for (name, keys, action) in commands() {
            if let Some(s) = fuzzy(q, name) {
                scored.push((s + if q.is_empty() { 0 } else { 5 }, Entry::Cmd { name, keys: self.keymap.hint(keys), action }));
            }
        }
        if !only_cmds {
            let mut places: Vec<(String, PathBuf, &'static str)> = Vec::new();
            for f in &self.settings.favorites {
                places.push((f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| f.display().to_string()), f.clone(), "Favorito"));
            }
            for (n, p) in &self.known {
                places.push((n.to_string(), p.clone(), "Lugar"));
            }
            for d in &self.drives {
                let root = d.root.clone();
                places.push((d.display_name(), root, "Unidad"));
            }
            for r in self.settings.recent.iter().take(30) {
                places.push((r.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| r.display().to_string()), r.clone(), "Reciente"));
            }
            let mut seen = std::collections::HashSet::new();
            for (name, path, kind) in places {
                if !seen.insert(path.clone()) {
                    continue;
                }
                // Por la ruta solo si la contiene tal cual (las letras sueltas por la ruta casan con todo).
                let s = fuzzy(q, &name).or_else(|| path.to_string_lossy().to_lowercase().contains(&q.to_lowercase()).then_some(5));
                if let Some(s) = s {
                    // Sin texto, primero lo reciente.
                    let bonus = if q.is_empty() && kind == "Reciente" { 50 } else { 8 };
                    scored.push((s + bonus, Entry::Place { name, path, kind }));
                }
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.truncate(if q.is_empty() { 12 } else { 8 });
        // Agrupados por tipo (cada grupo una vez), el grupo del mejor resultado primero.
        let first_is_cmd = scored.first().is_some_and(|(_, e)| matches!(e, Entry::Cmd { .. }));
        scored.sort_by_key(|(_, e)| matches!(e, Entry::Cmd { .. }) != first_is_cmd);
        let mut out: Vec<Entry> = scored.into_iter().map(|(_, e)| e).collect();
        if !only_cmds && p.files_for == q {
            out.extend(p.files.iter().take(30).cloned().map(Entry::File));
        }
        out
    }

    pub(super) fn palette_ui(&mut self, ctx: &egui::Context) {
        let Some(mut p) = self.palette.take() else { return };
        let pal = self.pal.clone();
        // Archivos del índice para lo escrito (en un hilo; casi siempre tarda milisegundos).
        let q = p.query.trim().to_string();
        if !q.starts_with('>') && q.chars().count() >= 2 && p.files_for != q && !p.searching {
            if let Some(index) = self.index.clone().filter(|i| i.any_ready()) {
                p.searching = true;
                let tx = self.tx.clone();
                let c = ctx.clone();
                let hidden = self.settings.show_hidden;
                super::spawn("paleta", move || {
                    let hits: Vec<PathBuf> = Matcher::new(&q).and_then(|m| index.search_all(&m, hidden, 400)).unwrap_or_default().into_iter().map(|h| h.path).collect();
                    let files = rank_files(hits, 30);
                    let _ = tx.send(Msg::PaletteFiles(q, files));
                    c.request_repaint();
                });
            }
        }
        let entries = self.palette_entries(&p);
        p.sel = p.sel.min(entries.len().saturating_sub(1));

        let mut chosen: Option<(usize, bool)> = None;
        let mut close = false;
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) && !entries.is_empty() {
                p.sel = (p.sel + 1) % entries.len();
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) && !entries.is_empty() {
                p.sel = (p.sel + entries.len() - 1) % entries.len();
            }
            if i.consume_key(Modifiers::COMMAND, Key::Enter) {
                chosen = Some((p.sel, true));
            } else if i.consume_key(Modifiers::NONE, Key::Enter) {
                chosen = Some((p.sel, false));
            }
            if i.consume_key(Modifiers::NONE, Key::Escape) {
                close = true;
            }
        });

        let screen = ctx.content_rect();
        let width = 620.0_f32.min(screen.width() - 40.0);
        let id = Id::unique("paleta-texto");
        let area = egui::Area::new(Id::unique("paleta"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_TOP, vec2(0.0, (screen.height() * 0.16).min(140.0)))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).corner_radius(14).inner_margin(Margin::same(0)).fill(pal.bg).show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    // Caja de texto grande, con la lupa.
                    let (bar, _) = ui.allocate_exact_size(vec2(width, 52.0), Sense::hover());
                    super::ui::draw_ico(ui.painter(), pos2(bar.left() + 26.0, bar.center().y), super::ui::Ico::Search, pal.text2);
                    let edit = egui::TextEdit::singleline(&mut p.query)
                        .id(id)
                        .frame(egui::Frame::NONE)
                        .font(body(19.0))
                        .hint_text("Buscar órdenes, carpetas y archivos  ( > solo órdenes )")
                        .desired_width(width - 64.0);
                    let r = ui.put(Rect::from_min_max(pos2(bar.left() + 46.0, bar.top() + 12.0), pos2(bar.right() - 14.0, bar.bottom() - 10.0)), edit);
                    if p.first {
                        r.request_focus();
                        p.first = false;
                    } else if !r.has_focus() && !close {
                        r.request_focus();
                    }
                    if r.changed() {
                        p.sel = 0;
                    }
                    if !entries.is_empty() {
                        let (sep, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
                        ui.painter().rect_filled(sep, 0.0, pal.sep);
                    }
                    // Alto explícito: dentro de un Area, la lista no crecería más que el fotograma anterior.
                    let groups = entries.iter().map(|e| std::mem::discriminant(e)).collect::<std::collections::HashSet<_>>().len();
                    let content = 12.0 + groups as f32 * 22.0 + entries.len() as f32 * 34.0 + if p.searching { 24.0 } else { 0.0 };
                    let h = content.min(420.0);
                    egui::ScrollArea::vertical().min_scrolled_height(h).max_height(h).auto_shrink([false, true]).show(ui, |ui| {
                        ui.add_space(6.0);
                        let mut last_group = "";
                        for (k, e) in entries.iter().enumerate() {
                            let group = match e {
                                Entry::Cmd { .. } => "Órdenes",
                                Entry::Place { .. } => "Lugares",
                                Entry::File(_) => "Archivos",
                            };
                            if group != last_group {
                                last_group = group;
                                let (gr, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
                                ui.painter().text(pos2(gr.left() + 18.0, gr.center().y + 2.0), Align2::LEFT_CENTER, group, semibold(11.0), pal.text3);
                            }
                            let (row, resp) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
                            if resp.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                                p.sel = k;
                            }
                            if resp.clicked() {
                                chosen = Some((k, false));
                            }
                            let selected = k == p.sel;
                            if selected {
                                ui.painter().rect_filled(row.shrink2(vec2(8.0, 1.0)), 7.0, pal.accent);
                                if resp.rect.top() < ui.clip_rect().top() || resp.rect.bottom() > ui.clip_rect().bottom() {
                                    resp.scroll_to_me(None);
                                }
                            }
                            let fg = if selected { Color32::WHITE } else { pal.text };
                            let fg2 = if selected { Color32::from_white_alpha(200) } else { pal.text3 };
                            let icon_c = pos2(row.left() + 30.0, row.center().y);
                            let (title, detail, right, icon_key): (String, String, String, Option<(IconKey, PathBuf)>) = match e {
                                Entry::Cmd { name, keys, .. } => (name.to_string(), String::new(), keys.clone(), None),
                                Entry::Place { name, path, kind } => (name.clone(), path.display().to_string(), kind.to_string(), Some((IconKey::Path(path.clone()), path.clone()))),
                                Entry::File(path) => {
                                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                                    let parent = path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                                    let key = if path.is_dir() { IconKey::Folder } else { IconKey::Ext(path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()) };
                                    (name, parent, String::new(), Some((key, path.clone())))
                                }
                            };
                            match icon_key {
                                Some((key, sample)) => {
                                    if let Some(tex) = icon_lookup(&mut self.icon_cache, &self.icons, key, IconSize::Small, Some(sample)) {
                                        let r = Rect::from_center_size(icon_c, vec2(20.0, 20.0));
                                        ui.painter().image(tex, r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                                    }
                                }
                                None => {
                                    let r = Rect::from_center_size(icon_c, vec2(20.0, 20.0));
                                    ui.painter().rect_filled(r, 5.0, if selected { Color32::from_white_alpha(50) } else { pal.control_hover });
                                    ui.painter().text(icon_c, Align2::CENTER_CENTER, "›", semibold(14.0), fg);
                                }
                            }
                            let right_w = if right.is_empty() {
                                0.0
                            } else {
                                let g = galley_trunc(ui.painter(), &right, body(11.5), fg2, 140.0);
                                let w = g.size().x;
                                ui.painter().galley(pos2(row.right() - 20.0 - w, row.center().y - g.size().y / 2.0), g, fg2);
                                w + 16.0
                            };
                            let text_left = row.left() + 52.0;
                            let avail = row.right() - 20.0 - right_w - text_left;
                            let g = galley_trunc(ui.painter(), &title, body(13.5), fg, avail * if detail.is_empty() { 1.0 } else { 0.55 });
                            let tw = g.size().x;
                            ui.painter().galley(pos2(text_left, row.center().y - g.size().y / 2.0), g, fg);
                            if !detail.is_empty() {
                                let g = galley_trunc(ui.painter(), &detail, body(11.5), fg2, avail - tw - 12.0);
                                ui.painter().galley(pos2(text_left + tw + 10.0, row.center().y - g.size().y / 2.0), g, fg2);
                            }
                        }
                        if p.searching {
                            let (r, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
                            ui.painter().text(pos2(r.left() + 18.0, r.center().y), Align2::LEFT_CENTER, "Buscando archivos…", body(11.5), pal.text3);
                        }
                        ui.add_space(6.0);
                    });
                });
            });
        // Clic fuera: se cierra.
        if ctx.input(|i| i.pointer.any_pressed()) && !ctx.pointer_interact_pos().is_some_and(|pos| area.response.rect.contains(pos)) {
            close = true;
        }
        let _ = BIG;
        if let Some((k, reveal)) = chosen
            && let Some(e) = entries.get(k).cloned()
        {
            match e {
                Entry::Cmd { action, .. } => self.apply(action),
                Entry::Place { path, .. } => {
                    if reveal {
                        self.apply(Action::NewTabAt(path));
                    } else {
                        self.navigate(path);
                    }
                }
                Entry::File(path) => {
                    if reveal || path.is_dir() {
                        if path.is_dir() && !reveal {
                            self.navigate(path);
                        } else {
                            self.apply(Action::OpenLocation(path));
                        }
                    } else {
                        self.apply(Action::OpenPath(path));
                    }
                }
            }
            return;
        }
        if !close {
            self.palette = Some(p);
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

/// Reordena lo encontrado en el índice para la paleta: primero lo personal (Escritorio,
/// Documentos, Descargas…), al final lo de herramientas y del sistema (.cargo, node_modules,
/// AppData, Windows…). Dentro de cada nivel se respeta el orden del índice.
pub fn rank_files(hits: Vec<PathBuf>, max: usize) -> Vec<PathBuf> {
    const NOISE: &[&str] = &["\\node_modules\\", "\\site-packages\\", "\\appdata\\", "\\windows\\", "\\program files", "\\programdata\\", "\\$recycle.bin\\", "\\target\\", "\\.git\\"];
    let personal: Vec<String> = [dirs::desktop_dir(), dirs::document_dir(), dirs::download_dir(), dirs::picture_dir(), dirs::video_dir(), dirs::audio_dir()]
        .into_iter()
        .flatten()
        .map(|p| p.to_string_lossy().to_lowercase())
        .collect();
    let level = |p: &PathBuf| {
        let s = p.to_string_lossy().to_lowercase();
        let hidden_dir = s.split('\\').rev().skip(1).any(|c| c.starts_with('.'));
        if NOISE.iter().any(|n| s.contains(n)) || hidden_dir {
            2
        } else if personal.iter().any(|h| s.starts_with(h.as_str())) {
            0
        } else {
            1
        }
    };
    let mut v: Vec<(u8, usize, PathBuf)> = hits.into_iter().enumerate().map(|(i, p)| (level(&p), i, p)).collect();
    v.sort_by_key(|(l, i, _)| (*l, *i));
    v.into_iter().take(max).map(|(_, _, p)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::{fuzzy, rank_files};
    use std::path::PathBuf;

    #[test]
    fn personal_first() {
        let docs = dirs::document_dir().unwrap();
        let v = vec![
            PathBuf::from(r"C:\Users\x\.cargo\registry\desc.rs"),
            PathBuf::from(r"C:\Proyectos\desc.txt"),
            docs.join("descuentos.xlsx"),
            PathBuf::from(r"C:\Windows\System32\desc.dll"),
        ];
        let r = rank_files(v, 10);
        assert_eq!(r[0], docs.join("descuentos.xlsx"));
        assert_eq!(r[1], PathBuf::from(r"C:\Proyectos\desc.txt"));
        assert!(r[3].to_string_lossy().contains("Windows") || r[3].to_string_lossy().contains(".cargo"));
    }

    #[test]
    fn fuzzy_ranks() {
        assert!(fuzzy("npc", "Nueva pestaña").is_none());
        assert!(fuzzy("nvp", "Nueva pestaña").is_some());
        let a = fuzzy("desc", "Descargas").unwrap();
        let b = fuzzy("desc", "Mis documentos escaneados").unwrap_or(0);
        assert!(a > b);
        assert_eq!(fuzzy("", "x"), Some(0));
    }
}
