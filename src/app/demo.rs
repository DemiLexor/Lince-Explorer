//! Modo de capturas para la documentación: con la variable `LINCE_CAPTURAS="paso;paso;…"` el
//! explorador hace solo lo que diga cada paso (elegir archivos, abrir una herramienta, un menú…),
//! sin tocar el ratón ni el teclado. Sin la variable no hace nada.
//!
//! Pasos: `sel:a|b`, `act:NOMBRE`, `paleta:texto`, `ajustes:N`, `buscar:texto`, `dir:texto`,
//! `menu:NOMBRE`, `pestaña:RUTA`, `ir:RUTA`, `activa:N`, `espera:N` (fotogramas), `estante+:a|b`,
//! `clave:COMPRIMIDO|contraseña`.

use std::collections::VecDeque;
use std::path::PathBuf;

use super::{Action, ExplorerApp};

#[derive(Default)]
pub struct Demo {
    steps: VecDeque<String>,
    frames: u32,
    /// Menú que se abre solo en el siguiente dibujo («herramientas», «mas», «ver», «ordenar», «nuevo»).
    pub menu: Option<String>,
}

impl Demo {
    pub fn from_env() -> Option<Demo> {
        let s = std::env::var("LINCE_CAPTURAS").ok()?;
        Some(Demo { steps: s.split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(), ..Default::default() })
    }
}

impl ExplorerApp {
    pub(super) fn demo_tick(&mut self) {
        let loading = self.tab().loading;
        let Some(d) = self.demo.as_mut() else { return };
        if d.steps.is_empty() {
            return;
        }
        self.ctx.request_repaint();
        d.frames += 1;
        if d.frames < 10 || loading {
            return;
        }
        if let Some(n) = d.steps.front().and_then(|s| s.strip_prefix("espera:")).and_then(|n| n.parse::<u32>().ok()) {
            if d.frames < n {
                return;
            }
        }
        d.frames = 0;
        let step = d.steps.pop_front().unwrap();
        let (cmd, arg) = step.split_once(':').unwrap_or((step.as_str(), ""));
        let arg = arg.to_string();
        match cmd {
            "sel" => {
                let names: Vec<String> = arg.split('|').map(|s| s.to_lowercase()).collect();
                let t = self.tab_mut();
                t.selected.clear();
                let hits: Vec<u32> = t.view.iter().copied().filter(|&i| names.contains(&t.items[i as usize].entry.name.to_lowercase())).collect();
                for i in hits {
                    t.selected.insert(i);
                    t.cursor = Some(i);
                    t.scroll_to = t.row_of(i);
                }
            }
            "act" => {
                let here = self.tab().path.clone();
                let a = match arg.as_str() {
                    "vistazo" => {
                        self.quicklook = true;
                        None
                    }
                    "mapa" => Some(Action::DiskMap(here)),
                    "duplicados" => Some(Action::FindDuplicatesHere),
                    "doble" => Some(Action::ToggleSplit),
                    "comparar" => Some(Action::Compare),
                    "sincronizar" => Some(Action::SyncSides),
                    "telefono" => Some(Action::PhoneReceive),
                    "telefono_qr" => {
                        self.phone.open = true;
                        self.phone_start();
                        None
                    }
                    "avanzada" => Some(Action::AdvancedSearch),
                    "comprimir" => Some(Action::CompressDialog),
                    "renombrar" => Some(Action::StartRename),
                    "tamaños" => Some(Action::FolderSizes),
                    "lista" => Some(Action::SetView(crate::settings::ViewMode::List)),
                    "iconos" => Some(Action::SetView(crate::settings::ViewMode::Icons)),
                    "columnas" => Some(Action::SetView(crate::settings::ViewMode::Columns)),
                    "galeria" => Some(Action::SetView(crate::settings::ViewMode::Gallery)),
                    "abrir" => Some(Action::OpenSelected),
                    "servidor" => Some(Action::ConnectServer),
                    "estante" => Some(Action::ShelfAdd(Vec::new())),
                    "reglas" => Some(Action::Rules),
                    "versiones" => Some(Action::Versions(PathBuf::new())),
                    "boveda" => Some(Action::NewVault),
                    "organizar" => Some(Action::Organize),
                    "cerrar_boveda" => Some(Action::LockVault(PathBuf::new())),
                    x if x.starts_with("imagen") => x[6..].parse().ok().map(Action::ImageTool),
                    "metadatos" => self.tab().selected_paths().into_iter().next().map(Action::ImageMeta),
                    "git" => Some(Action::GitWindow(PathBuf::new(), 0)),
                    "git_cambios" => Some(Action::GitWindow(PathBuf::new(), 1)),
                    "personalizar" => Some(Action::CustomizeFolder(PathBuf::new())),
                    "mini" => {
                        self.toggle_mini();
                        None
                    }
                    x if x.starts_with("etiqueta") => x[8..].parse().ok().map(Action::ToggleTag),
                    _ => None,
                };
                if let Some(a) = a {
                    self.apply(a);
                }
            }
            "paleta" => self.apply(Action::Palette(arg)),
            // `estante+:RUTA|RUTA`: deja esas rutas en el estante (de carpetas distintas).
            "estante+" => self.apply(Action::ShelfAdd(arg.split('|').map(PathBuf::from).collect())),
            // `clave:COMPRIMIDO|contraseña`: como si se hubiera escrito la contraseña.
            "clave" => {
                if let Some((a, pw)) = arg.split_once('|') {
                    crate::archive::set_password(std::path::Path::new(a), pw);
                }
            }
            // `estilo:CARPETA|color=RRGGBB|badge=nombre|icon=RUTA|bg=RRGGBB|bgimg=RUTA`.
            "estilo" => {
                let mut parts = arg.split('|');
                let dir = PathBuf::from(parts.next().unwrap_or_default());
                let mut st = crate::identity::Style::default();
                let rgb = |v: &str| (v.len() == 6).then(|| [0, 2, 4].map(|i| u8::from_str_radix(&v[i..i + 2], 16).unwrap_or(0)));
                for p in parts {
                    match p.split_once('=') {
                        Some(("color", v)) => st.color = rgb(v),
                        Some(("badge", v)) => st.badge = Some(v.to_string()),
                        Some(("icon", v)) => st.icon = Some(PathBuf::from(v)),
                        Some(("bg", v)) => st.bg_color = rgb(v),
                        Some(("bgimg", v)) => st.bg_image = Some(PathBuf::from(v)),
                        _ => {}
                    }
                }
                crate::identity::set(&dir, st);
            }
            "mini_dir" => self.mini_enter(PathBuf::from(arg)),
            "arrastrar" => {
                let paths = self.tab().selected_paths();
                self.start_drag(paths);
                self.demo_drag = Some(arg);
            }
            // `mini:texto`: escribe en la búsqueda de Lince Mini.
            "mini" => {
                if let Some(m) = self.mini.as_mut() {
                    m.query = arg;
                }
            }
            "ajustes" => {
                self.prefs.open = true;
                self.prefs.tab = arg.parse().unwrap_or(0);
            }
            "buscar" => {
                self.tab_mut().filter = arg;
                self.filter_changed();
                if self.settings.scope != crate::settings::Scope::ThisFolder {
                    self.apply(Action::RunSearch);
                }
            }
            "dir" => {
                self.address_edit = Some(arg);
                self.focus_address = true;
            }
            "menu" => d_menu(self, arg),
            "pestaña" => self.apply(Action::NewTabAt(PathBuf::from(arg))),
            "ir" => self.apply(Action::Navigate(PathBuf::from(arg))),
            "activa" => {
                if let Ok(i) = arg.parse::<usize>() {
                    self.apply(Action::SelectTab(i));
                }
            }
            _ => {}
        }
    }

    /// ¿Hay que abrir solo este menú ahora? (una vez).
    pub(super) fn demo_menu(&mut self, name: &str) -> bool {
        match self.demo.as_mut() {
            Some(d) if d.menu.as_deref() == Some(name) => {
                d.menu = None;
                true
            }
            _ => false,
        }
    }
}

fn d_menu(app: &mut ExplorerApp, name: String) {
    if let Some(d) = app.demo.as_mut() {
        d.menu = Some(name);
    }
}
