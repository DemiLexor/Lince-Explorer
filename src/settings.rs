//! Preferencias y sesión (pestañas abiertas), en `%APPDATA%\Explorador\config.json`.
//! Las etiquetas de color de cada archivo van aparte, en `etiquetas.json`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::app::tab::SortCol;

pub const APP_NAME: &str = "Lince Explorer";
/// Nombre de las carpetas de datos (`%APPDATA%\Lince`, `%LOCALAPPDATA%\Lince`).
pub const DATA_DIR: &str = "Lince";
/// Cómo se llamaban antes de «Lince Explorer»: se traen una vez al arrancar.
const OLD_DATA_DIR: &str = "Explorador";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Scope {
    /// Filtrar lo que hay en la carpeta actual.
    ThisFolder,
    /// Buscar en la carpeta y todas sus subcarpetas.
    Subfolders,
    /// Buscar en todas las unidades indexadas ("Este Mac" en el Finder).
    Everywhere,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
    /// Lo que diga Windows (Configuración › Personalización › Colores).
    System,
}

/// El aspecto de la interfaz.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum UiStyle {
    /// Windows 11 (WinUI 3 / Fluent): Mica, selección con barrita de acento, esquinas pequeñas.
    WinUi,
    /// Material 3 (Android): colores tonales sacados del acento, cápsulas, esquinas grandes.
    Material,
    /// macOS (el Finder), con Liquid Glass si hay transparencia.
    Mac,
}

/// El material de Windows 11 que se ve detrás de la ventana.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Backdrop {
    Off,
    /// Mica: el color del fondo de escritorio, muy suave.
    Mica,
    /// Acrylic: lo que hay detrás, desenfocado (el «cristal» de Liquid Glass).
    Acrylic,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ViewMode {
    Icons,
    List,
    Columns,
    Gallery,
}

/// Lo que se recuerda de cada pestaña además de su carpeta: fijada y su nombre propio.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TabInfo {
    pub pinned: bool,
    pub label: Option<String>,
}

/// Una búsqueda guardada en la barra lateral (como las carpetas inteligentes del Finder).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SavedSearch {
    pub name: String,
    pub query: String,
    pub scope: Scope,
    pub path: PathBuf,
}

/// Una etiqueta de color, como las del Finder.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TagDef {
    pub name: String,
    pub rgb: [u8; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    /// Estilo de la interfaz: Windows 11, Material 3 o macOS.
    pub ui_style: UiStyle,
    /// Color de acento propio (`None` = el de Windows).
    pub accent: Option<[u8; 3]>,
    /// Material translúcido de Windows 11 detrás de la ventana.
    pub backdrop: Backdrop,
    /// Cuánto se transparenta (0 casi opaco … 1 casi todo cristal).
    pub glass: f32,
    /// Redondez de las esquinas (0 cuadradas, 1 la del estilo, 2 el doble).
    pub roundness: f32,
    /// Tamaño de toda la interfaz (1 = 100 %).
    pub ui_scale: f32,
    /// Filas alternas en la lista (`None` = lo del estilo: solo en macOS).
    pub stripes: Option<bool>,
    pub show_hidden: bool,
    /// Botones de la ventana a la derecha, como en Windows (si no, a la izquierda, como en macOS).
    pub controls_right: bool,
    /// Iconos de archivo por extensión al estilo Material (si no, los de Windows).
    pub material_icons: bool,
    /// Tamaño de los iconos en la vista de iconos, en puntos (16 pequeños … 192 muy grandes).
    pub icon_px: f32,
    /// Indexar las unidades locales para buscar al instante.
    pub index_drives: bool,
    pub scope: Scope,
    pub sort: (SortCol, bool),
    pub view: ViewMode,
    pub favorites: Vec<PathBuf>,
    pub tabs: Vec<PathBuf>,
    /// Fijada y nombre de cada pestaña de `tabs` (mismo orden).
    pub tab_info: Vec<TabInfo>,
    pub active_tab: usize,
    pub sidebar: bool,
    pub sidebar_width: f32,
    pub path_bar: bool,
    /// Panel de vista previa a la derecha.
    pub preview: bool,
    pub preview_width: f32,
    /// Anchos de las columnas Fecha, Tamaño, Clase y Carpeta de la vista de lista.
    pub col_widths: [f32; 4],
    pub tags: Vec<TagDef>,
    /// Carpetas visitadas hace poco, la última primero.
    pub recent: Vec<PathBuf>,
    pub searches: Vec<SavedSearch>,
    /// Minutos sin buscar en una unidad antes de soltar su índice de la memoria.
    pub index_sleep_min: u32,
    /// Índice rápido: diario USN en vivo y MFT sin preguntar (ver `win::fastindex`).
    pub fast_index: bool,
    /// Dónde se guarda lo que llega del teléfono (`None` = Descargas\Del teléfono).
    pub phone_dest: Option<PathBuf>,
    /// Ctrl+Alt+Espacio abre la paleta desde cualquier aplicación.
    pub global_hotkey: bool,
    /// El atajo global abre Lince Mini (si no, la ventana entera con la paleta).
    pub hotkey_mini: bool,
    /// Equipos de la red visitados (`\\nombre`), para la sección «Red».
    pub servers: Vec<String>,
    /// Al cerrar la ventana se queda en segundo plano: volver a abrirla es instantáneo.
    pub background: bool,
    /// Atajos cambiados por el usuario (orden → combinaciones); lo que no está, por defecto.
    pub shortcuts: HashMap<String, Vec<String>>,
    /// Reglas automáticas (ordenar lo que llega a una carpeta).
    pub rules: Vec<crate::rules::Rule>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: Theme::Light,
            ui_style: UiStyle::WinUi,
            accent: None,
            backdrop: Backdrop::Mica,
            glass: 0.5,
            roundness: 1.0,
            ui_scale: 1.0,
            stripes: None,
            show_hidden: false,
            index_drives: true,
            scope: Scope::Subfolders,
            sort: (SortCol::Name, true),
            view: ViewMode::List,
            favorites: Vec::new(),
            tabs: Vec::new(),
            controls_right: true,
            material_icons: true,
            icon_px: 64.0,
            active_tab: 0,
            sidebar: true,
            sidebar_width: 200.0,
            path_bar: true,
            preview: true,
            preview_width: 330.0,
            col_widths: [170.0, 90.0, 150.0, 260.0],
            tags: default_tags(),
            recent: Vec::new(),
            searches: Vec::new(),
            tab_info: Vec::new(),
            index_sleep_min: 5,
            fast_index: false,
            phone_dest: None,
            global_hotkey: true,
            hotkey_mini: true,
            servers: Vec::new(),
            background: true,
            shortcuts: HashMap::new(),
            rules: Vec::new(),
        }
    }
}

/// Los siete colores del Finder.
pub fn default_tags() -> Vec<TagDef> {
    [
        ("Rojo", [255, 69, 58]),
        ("Naranja", [255, 159, 10]),
        ("Amarillo", [255, 204, 0]),
        ("Verde", [48, 209, 88]),
        ("Azul", [10, 132, 255]),
        ("Morado", [191, 90, 242]),
        ("Gris", [152, 152, 157]),
    ]
    .into_iter()
    .map(|(n, rgb)| TagDef { name: n.into(), rgb })
    .collect()
}

pub fn config_dir() -> PathBuf {
    // Para pruebas y mediciones: una carpeta de configuración aparte, sin tocar la del usuario.
    if let Some(d) = std::env::var_os("EXPLORADOR_CONFIG").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join(DATA_DIR)
}

/// Cachés de esta máquina (iconos, el tiempo del dispositivo gráfico): `%LOCALAPPDATA%`, o la
/// carpeta de `EXPLORADOR_CONFIG` en pruebas.
pub fn cache_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("EXPLORADOR_CONFIG").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join(DATA_DIR)
}

/// Índices de búsqueda: datos de caché, en `%LOCALAPPDATA%` (no viajan con el perfil móvil).
pub fn index_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join(DATA_DIR).join("indices")
}

/// La primera vez como «Lince Explorer»: se copian la configuración y las etiquetas de la
/// carpeta antigua (que queda como estaba) y se mueven los índices y cachés (para no duplicar
/// cientos de MB). Si algo falla, se empieza de cero sin más.
pub fn migrate_old_data() {
    if std::env::var_os("EXPLORADOR_CONFIG").is_some_and(|d| !d.is_empty()) {
        return;
    }
    if let Some(base) = dirs::config_dir() {
        let (old, new) = (base.join(OLD_DATA_DIR), base.join(DATA_DIR));
        if old.join("config.json").exists() && !new.exists() && std::fs::create_dir_all(&new).is_ok() {
            for f in ["config.json", "etiquetas.json"] {
                let _ = std::fs::copy(old.join(f), new.join(f));
            }
        }
    }
    if let Some(base) = dirs::data_local_dir() {
        let (old, new) = (base.join(OLD_DATA_DIR), base.join(DATA_DIR));
        if old.exists() && !new.exists() {
            let _ = std::fs::rename(&old, &new);
        }
    }
}

fn write_atomic(name: &str, s: String) {
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let tmp = dir.join(format!("{name}.tmp"));
    if std::fs::write(&tmp, s).is_ok() {
        let _ = std::fs::rename(tmp, dir.join(name));
    }
}

impl Settings {
    pub fn load() -> Settings {
        let mut s: Settings = std::fs::read_to_string(config_dir().join("config.json"))
            .ok()
            // Un archivo editado a mano puede llevar BOM (el Bloc de notas, PowerShell 5).
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default();
        if s.tags.is_empty() {
            s.tags = default_tags();
        }
        s
    }

    pub fn save(&self) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            write_atomic("config.json", s);
        }
    }

    pub fn is_dark(&self) -> bool {
        match self.theme {
            Theme::Light => false,
            Theme::Dark => true,
            Theme::System => crate::win::shell::system_dark(),
        }
    }
}

/// Etiquetas puestas a cada archivo: ruta en minúsculas → (ruta tal cual, números de etiqueta).
#[derive(Default)]
pub struct Tags {
    map: HashMap<String, (PathBuf, Vec<u8>)>,
    /// Dónde se guardan (`None` en las pruebas: no se escribe nada).
    file: Option<PathBuf>,
}

fn tag_key(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

impl Tags {
    pub fn load() -> Tags {
        let file = config_dir().join("etiquetas.json");
        let map = std::fs::read_to_string(&file)
            .ok()
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default();
        Tags { map, file: Some(file) }
    }

    fn save(&self) {
        if self.file.is_some()
            && let Ok(s) = serde_json::to_string(&self.map)
        {
            write_atomic("etiquetas.json", s);
        }
    }

    pub fn get(&self, p: &Path) -> &[u8] {
        if self.map.is_empty() {
            return &[];
        }
        self.map.get(&tag_key(p)).map_or(&[], |(_, v)| v.as_slice())
    }

    /// Las etiquetas que tiene al menos un archivo (la barra lateral solo muestra esas).
    pub fn in_use(&self) -> u64 {
        self.map.values().flat_map(|(_, v)| v).fold(0, |m, &t| m | 1u64.checked_shl(t as u32).unwrap_or(0))
    }

    pub fn has(&self, p: &Path, tag: u8) -> bool {
        self.get(p).contains(&tag)
    }

    /// Pone la etiqueta a todos si alguno no la tiene; si ya la tienen todos, se la quita.
    pub fn toggle(&mut self, paths: &[PathBuf], tag: u8) {
        let all = paths.iter().all(|p| self.has(p, tag));
        for p in paths {
            let k = tag_key(p);
            let (_, v) = self.map.entry(k.clone()).or_insert_with(|| (p.clone(), Vec::new()));
            if all {
                v.retain(|&t| t != tag);
            } else if !v.contains(&tag) {
                v.push(tag);
                v.sort_unstable();
            }
            if v.is_empty() {
                self.map.remove(&k);
            }
        }
        self.save();
    }

    pub fn clear(&mut self, paths: &[PathBuf]) {
        for p in paths {
            self.map.remove(&tag_key(p));
        }
        self.save();
    }

    /// Tras cambiar el nombre, la etiqueta sigue al archivo.
    pub fn renamed(&mut self, old: &Path, new: &Path) {
        if let Some((_, v)) = self.map.remove(&tag_key(old)) {
            self.map.insert(tag_key(new), (new.to_path_buf(), v));
            self.save();
        }
    }

    /// Rutas con esta etiqueta.
    pub fn with_tag(&self, tag: u8) -> Vec<PathBuf> {
        self.map.values().filter(|(_, v)| v.contains(&tag)).map(|(p, _)| p.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_toggle_rename_clear() {
        let mut t = Tags::default();
        let a = PathBuf::from(r"C:\Fotos\Playa.jpg");
        let b = PathBuf::from(r"C:\Fotos\Monte.jpg");
        // Poner a los dos; mayúsculas distintas son la misma ruta en Windows.
        t.toggle(&[a.clone(), b.clone()], 0);
        assert!(t.has(&PathBuf::from(r"c:\fotos\playa.JPG"), 0));
        assert_eq!(t.with_tag(0).len(), 2);
        // Si no todos la tienen, se pone; si todos, se quita.
        t.toggle(std::slice::from_ref(&a), 3);
        t.toggle(&[a.clone(), b.clone()], 3);
        assert!(t.has(&b, 3));
        t.toggle(&[a.clone(), b.clone()], 3);
        assert!(!t.has(&a, 3) && !t.has(&b, 3));
        // La etiqueta sigue al archivo renombrado, con su nombre tal cual.
        let a2 = PathBuf::from(r"C:\Fotos\Playa 2026.jpg");
        t.renamed(&a, &a2);
        assert!(!t.has(&a, 0));
        assert!(t.with_tag(0).contains(&a2));
        t.clear(std::slice::from_ref(&b));
        assert_eq!(t.get(&b), &[] as &[u8]);
        assert_eq!(t.with_tag(0), vec![a2]);
    }

    #[test]
    fn settings_load_tolerates_old_and_bom() {
        // Una configuración antigua (con `dark`, sin `theme`) y con BOM sigue cargando.
        let old = "\u{feff}{\"dark\": true, \"sidebar\": false}";
        let s: Settings = serde_json::from_str(old.trim_start_matches('\u{feff}')).unwrap();
        assert!(!s.sidebar);
        assert_eq!(s.theme, Theme::Light);
        assert_eq!(s.tags.len(), 7);
    }
}
