//! La aplicación: pestañas, trabajos en segundo plano y acciones sobre archivos.
//! El hilo de la interfaz nunca espera al disco: listar, buscar, abrir y copiar corren en hilos
//! y devuelven su resultado como mensajes.

pub mod tab;
mod panels;
pub mod undo;
mod bulk;
mod demo;
mod palette;
mod split;
mod columns;
mod diskmap;
mod dupes;
mod phone;
mod opsui;
mod prefs;
pub mod keymap;
mod sheets;
mod compare;
mod sync;
mod highlight;
mod archedit;
mod background;
mod shelf;
mod tools2;
mod smart;
mod mini;
mod dnd;
mod looks;
pub(crate) mod places;
mod look;
mod ui;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, unbounded};
use rayon::prelude::*;

use crate::core::entry::Entry;
use crate::core::query::Query;
use crate::search::service::Service;
use crate::settings::{Scope, Settings, Tags, Theme, ViewMode};
use crate::win::drives::Drive;
use crate::win::icons::{IconData, IconKey, IconReq, IconSize, IconWorker};
use crate::win::preview::{PreviewMsg, PreviewReq, PreviewWorker, Slot};
use crate::win::{clipboard, listing, shell};
use tab::{Item, Mode, SortCol, Tab};
use undo::UndoOp;

/// Como mucho tantos resultados por búsqueda (más no se leen, y se tarda en dibujar el scroll).
const MAX_RESULTS: usize = 20_000;

pub enum Msg {
    Batch { tab: u64, generation: u64, items: Vec<Item> },
    Done { tab: u64, generation: u64, result: Result<usize, String> },
    /// Cómo se resolvió una búsqueda (índice o recorrido; si había demasiados candidatos).
    SearchInfo { tab: u64, generation: u64, indexed: bool, note: Option<&'static str> },
    FsChanged(u64),
    Drives(Vec<Drive>),
    OpDone(Result<(), String>),
    /// Algo hecho que se puede deshacer.
    Undoable(UndoOp),
    /// Terminó un deshacer (`false`) o rehacer (`true`).
    UndoDone(UndoOp, bool, Result<(), String>),
    /// Tamaño calculado de una carpeta.
    DirSize(PathBuf, u64),
    /// Terminó el cálculo de tamaños de carpetas.
    DirSizesDone(usize),
    /// Archivos del índice para lo escrito en la paleta.
    PaletteFiles(String, Vec<PathBuf>),
    /// Listado de una carpeta para la vista de columnas.
    ColumnList(PathBuf, Vec<(String, bool)>),
    /// Se pulsó el atajo global.
    Hotkey,
    /// Otra instancia pidió abrir esto (o solo traer la ventana delante).
    OpenExternal(Option<PathBuf>),
    /// Duplicados mandados a la Papelera.
    DupesRemoved(Vec<PathBuf>, Result<(), String>),
    Info(String),
    /// Equipos encontrados en la red local.
    Computers(Vec<String>),
    /// Terminó el ayudante que indexa desde la MFT (su resumen).
    MftDone(Result<String, String>),
    /// Terminó de activarse (`true`) o quitarse el índice rápido; `bool` final: indexar después.
    FastIndexDone(bool, Result<String, String>, bool),
    /// Archivos (nombre en minúsculas) cuyo contenido difiere entre los dos lados, y cuántos se leyeron.
    CompareContent(Vec<String>, usize),
    SyncPlan(u64, sync::Plan),
    /// Se terminó de cambiar un comprimido (y qué seleccionar al volver a listarlo).
    ArchiveEdited(PathBuf, Option<String>),
    /// Lo que hay en la Papelera.
    TrashList { tab: u64, generation: u64, list: Vec<crate::win::trash::Trashed> },
    /// Se restauró o eliminó algo de la Papelera.
    TrashChanged(Result<String, String>),
    /// Un comprimido pidió contraseña: preguntarla y repetir `Action` (`true` si la dada falló).
    NeedPassword(PathBuf, Action, bool),
    /// Una regla automática movió o copió un archivo (origen, destino, copiado).
    RuleDone(Result<(PathBuf, PathBuf, bool), String>),
    /// Terminó «Ordenar ahora».
    RulesApplied(Vec<Result<(PathBuf, PathBuf, bool), String>>),
    /// Versiones anteriores encontradas de un archivo (y si hay de dónde sacarlas).
    Versions(PathBuf, Vec<crate::win::versions::Version>, bool),
    /// Terminó abrir, guardar o restaurar una versión (`true` = restaurada).
    VersionDone(Result<String, String>, bool),
    VaultCreated(Result<PathBuf, String>),
    /// Terminó «Organizar»: lo movido y los errores.
    Organized(Vec<(PathBuf, PathBuf)>, Vec<String>),
    /// Imágenes creadas con las herramientas de imagen (original, nueva) y los errores.
    ImagesDone(Vec<(PathBuf, PathBuf)>, Vec<String>),
    ExtractedHere(PathBuf, Result<Vec<PathBuf>, String>),
    /// Resultado de comprobar un comprimido (archivos y bytes leídos).
    Verified(PathBuf, Result<(usize, u64), String>),
    /// Estado de Git y cambios de una carpeta.
    Git(PathBuf, Result<crate::win::devtools::GitStatus, String>, Result<String, String>),
    /// Archivos encontrados en Lince Mini para un texto.
    MiniFiles(String, mini::Info),
    /// Lo que hay en una carpeta de Lince Mini (`None`: estante, recientes y lugares).
    MiniListing(Option<PathBuf>, mini::Info),
}

#[derive(Clone, Debug)]
pub enum Action {
    /// Mostrar u ocultar la fila de filtros de la búsqueda.
    AdvancedSearch,
    /// Poner (o quitar, con texto vacío) un filtro `clave:valor` en la búsqueda.
    SetFilter(&'static str, String),
    SaveSearch,
    OpenSearch(usize),
    DeleteSearch(usize),
    Navigate(PathBuf),
    NewTabAt(PathBuf),
    OpenSelected,
    OpenPath(PathBuf),
    OpenWith(PathBuf),
    /// Ir a la carpeta de un resultado de búsqueda con él seleccionado.
    OpenLocation(PathBuf),
    Back,
    Forward,
    Up,
    Refresh,
    NewTab,
    CloseTab(usize),
    SelectTab(usize),
    /// Fijar o soltar una pestaña.
    PinTab(usize),
    /// Empezar a poner nombre a una pestaña.
    RenameTab(usize),
    /// Llevar la pestaña de una posición a otra (arrastrándola).
    MoveTab(usize, usize),
    Copy,
    Cut,
    Paste(PathBuf),
    CopyPath,
    StartRename,
    Recycle,
    AskDelete,
    NewFolder,
    NewTextFile,
    /// Verbo del menú de Windows sobre lo seleccionado (girar, fondo de escritorio, compartir).
    ShellVerb(&'static str),
    InvertSelection,
    SelectNone,
    Properties(PathBuf),
    Terminal(PathBuf),
    Reveal(PathBuf),
    Pin(PathBuf),
    Unpin(PathBuf),
    RunSearch,
    ClearSearch,
    SetScope(Scope),
    SetView(ViewMode),
    SetTheme(Theme),
    /// Pone o quita una etiqueta a la selección.
    ToggleTag(u8),
    ClearTags,
    /// Muestra los archivos con esta etiqueta.
    ShowTag(u8),
    Undo,
    Redo,
    /// Menú contextual de Windows (vacío: el de la selección).
    ShellMenu(Vec<PathBuf>),
    /// Empezó a arrastrarse este elemento (con la selección, si es parte de ella).
    DragOut(u32),
    /// Clic sobre el nombre de lo único seleccionado (para editarlo tras una pausa).
    SlowClick(u32),
    /// Calcula lo que ocupa cada carpeta de la vista.
    FolderSizes,
    ToggleSidebar,
    TogglePreview,
    ToggleHidden,
    GoTo,
    FocusSearch,
    TerminalHere,
    CloseActiveTab,
    /// Muestra (o quita) el mapa de uso del disco de esta carpeta.
    DiskMap(PathBuf),
    /// El mapa de uso del disco de la carpeta actual.
    DiskMapHere,
    /// Busca archivos duplicados en esta carpeta y sus subcarpetas.
    FindDuplicates(PathBuf),
    FindDuplicatesHere,
    /// Abre la ventana para recibir archivos del teléfono por la red local.
    PhoneReceive,
    /// «Comprimir…» con opciones (formato y contraseña).
    CompressDialog,
    /// «Conectarse a un servidor»: la hoja de ir a la carpeta con `\\`.
    ConnectServer,
    /// Rehacer los índices leyendo la MFT (pide permiso de administrador).
    MftIndex,
    /// Activar o quitar el índice rápido (MFT + diario USN; pide permiso de administrador).
    FastIndex(bool),
    /// Comparar los dos lados de la vista doble.
    Compare,
    SyncSides,
    /// Copiar (`false`) o mover (`true`) lo seleccionado al otro lado de la vista doble.
    ToOtherSide(bool),
    /// Quitar un equipo de la sección «Red».
    ForgetServer(String),
    /// Abrir la ventana de Configuración.
    Settings,
    /// Cerrar del todo (aunque esté activado quedarse en segundo plano).
    Quit,
    /// Papelera: devolver lo elegido a donde estaba.
    TrashRestore,
    /// Papelera: vaciarla entera (pregunta antes).
    TrashEmpty,
    /// Comparte estos archivos para descargarlos desde el teléfono (vacío = la selección).
    SendToPhone(Vec<PathBuf>),
    /// Extrae este comprimido en una carpeta nueva junto a él.
    Extract(PathBuf),
    /// Extrae estos elementos de dentro de un comprimido en la carpeta donde está el comprimido.
    ExtractItems(Vec<PathBuf>),
    /// Comprime la selección en un ZIP.
    Compress,
    /// Abre la paleta de comandos con este texto.
    Palette(String),
    ToggleSplit,
    /// Ir a una carpeta con un elemento suyo seleccionado (vista de columnas).
    NavigateSelect(PathBuf, String),
    /// Vista de columnas: → entra en la carpeta seleccionada, ← vuelve a la de arriba.
    ColumnRight,
    ColumnLeft,
    /// Pasa el foco al otro lado de la vista doble.
    SwitchPane,
    /// Dejar en el estante (vacío = la selección).
    ShelfAdd(Vec<PathBuf>),
    ShelfToggle,
    /// Copiar (`false`) o mover (`true`) lo del estante a la carpeta actual.
    ShelfDrop(bool),
    ShelfClear,
    /// La ventana de las reglas automáticas.
    Rules,
    /// Versiones anteriores de un archivo (vacío = el seleccionado).
    Versions(PathBuf),
    NewVault,
    /// Cerrar una bóveda (vacío = en la que se está).
    LockVault(PathBuf),
    /// Organizar la carpeta actual en subcarpetas por tipo de archivo.
    Organize,
    /// Herramienta de imagen para lo elegido: 0 convertir, 1 redimensionar, 2 comprimir, 3 sin metadatos.
    ImageTool(u8),
    ImageMeta(PathBuf),
    /// Comparar las dos imágenes elegidas (en la vista rápida).
    CompareImages,
    /// Extraer el contenido de un comprimido junto a él (sin carpeta nueva).
    ExtractHere(PathBuf),
    VerifyArchive(PathBuf),
    OpenEditor(PathBuf),
    /// La ventana de Git de una carpeta (0 archivos cambiados, 1 cambios).
    GitWindow(PathBuf, u8),
    /// Color, insignia, icono y fondo de una carpeta.
    CustomizeFolder(PathBuf),
}

/// Lo que hay cargado de la vista previa de un archivo, en un hueco (panel, vista rápida, ratón).
pub struct PvState {
    pub path: PathBuf,
    pub image: Option<egui::TextureHandle>,
    pub frames: Vec<Option<egui::TextureHandle>>,
    /// Páginas de un PDF (las que ya llegaron).
    pub pages: Vec<Option<egui::TextureHandle>>,
    pub duration_ms: Option<u64>,
    pub text: Option<String>,
    pub props: Vec<(String, String)>,
    pub loading: bool,
    pub since: Instant,
}

pub struct Rename {
    pub tab: u64,
    pub item: u32,
    pub text: String,
    pub first: bool,
}

pub struct ExplorerApp {
    pub settings: Settings,
    pub tabs: Vec<Tab>,
    pub active: usize,
    next_id: u64,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ctx: egui::Context,
    pub(crate) icons: IconWorker,
    pub(crate) icon_cache: HashMap<(IconKey, IconSize), Option<egui::TextureHandle>>,
    thumbs: usize,
    thumbs_checked: usize,
    pub tags: Tags,
    pub pal: ui::Palette,
    /// Columnas de la vista de iconos en el último fotograma (para moverse con las flechas).
    pub grid_cols: usize,
    pub preview: PreviewWorker,
    pub pv: HashMap<Slot, PvState>,
    /// Vista rápida (Espacio) abierta.
    pub quicklook: bool,
    /// El reproductor de la vista rápida (vídeo o audio con sonido) y lo que no se pudo abrir.
    pub player: Option<crate::win::player::Player>,
    pub player_failed: Option<PathBuf>,
    /// Comparando dos archivos en la vista rápida: sus líneas alineadas y si son iguales.
    pub look_diff: Option<look::LookDiff>,
    /// Vídeo bajo el ratón: ruta y desde cuándo.
    pub hover: Option<(PathBuf, Instant)>,
    pub type_names: HashMap<String, String>,
    /// Los iconos pequeños tal como llegaron del shell, para guardarlos en disco al cerrar.
    icon_store: HashMap<(IconKey, IconSize), IconData>,
    icon_store_dirty: bool,
    pub drives: Vec<Drive>,
    /// Equipos que anuncia la red (se buscan al arrancar y cada pocos minutos).
    pub computers: Vec<String>,
    /// El ayudante de la MFT está trabajando.
    pub mft_running: bool,
    /// Comparando los dos lados.
    pub compare: Option<compare::Compare>,
    pub sync: Option<sync::SyncDlg>,
    pub index: Option<Arc<Service>>,
    pub address_edit: Option<String>,
    /// Pestaña a la que se le está poniendo nombre (id) y el texto.
    pub tab_rename: Option<(u64, String)>,
    pub focus_address: bool,
    /// Sugerencia marcada con las flechas en la barra de direcciones.
    pub addr_sel: Option<usize>,
    /// Subcarpetas de la carpeta que se está escribiendo (se lee una vez por carpeta).
    pub addr_dir: Option<(PathBuf, Vec<String>)>,
    pub focus_search: bool,
    pub rename: Option<Rename>,
    pub confirm_delete: Option<Vec<PathBuf>>,
    /// Confirmar eliminar de la Papelera (lo elegido, o vaciarla entera).
    pub trash_confirm: Option<(Vec<crate::win::trash::Trashed>, bool)>,
    /// El borrado para siempre en marcha (desde la Papelera), con su progreso.
    pub trash_purge: Option<places::PurgeRun>,
    pub status: Option<(String, bool, Instant)>,
    pub cut: HashSet<PathBuf>,
    pub search_due: Option<Instant>,
    typeahead: (String, Instant),
    pub known: Vec<(&'static str, PathBuf)>,
    pub show_about: bool,
    /// El mapa de uso del disco (sustituye a la lista en su pestaña).
    pub diskmap: Option<diskmap::DiskMap>,
    /// La búsqueda de duplicados (sustituye a la lista en su pestaña).
    pub dupes: Option<dupes::Dupes>,
    /// Recibir archivos del teléfono por la red local.
    pub phone: phone::Phone,
    /// La ventana de Configuración.
    pub prefs: prefs::Prefs,
    pub keymap: keymap::Keymap,
    /// La hoja «Comprimir…».
    pub pack: Option<sheets::PackDlg>,
    /// Pidiendo la contraseña de un comprimido.
    pub pw: Option<sheets::PwPrompt>,
    /// Cola de copiar y mover.
    pub ops: Arc<crate::ops::Queue>,
    /// Operaciones ya terminadas y avisadas.
    pub ops_seen: HashSet<u64>,
    /// El panel de operaciones desplegado.
    pub ops_open: bool,
    pub undo: Vec<UndoOp>,
    pub redo: Vec<UndoOp>,
    /// Hay un deshacer o rehacer en curso.
    undo_busy: bool,
    /// Lo último arrastrado hacia fuera: si vuelve a soltarse en esta misma ventana, se ignora.
    drag_echo: Option<(Vec<PathBuf>, Instant)>,
    /// Diálogo de cambiar el nombre de varios.
    pub bulk: Option<bulk::BulkRename>,
    /// El estante (archivos de varias carpetas para soltarlos juntos en otra).
    pub shelf: shelf::Shelf,
    pub rules_dlg: Option<tools2::RulesDlg>,
    /// Vigila las carpetas de las reglas automáticas.
    rule_watch: Option<crate::rules::Watcher>,
    pub versions: Option<tools2::VersionsDlg>,
    pub vault_new: Option<tools2::NewVault>,
    pub organize: Option<tools2::OrganizeDlg>,
    /// Ventanas de las acciones contextuales y de «Personalizar carpeta».
    pub smart: smart::Dialogs,
    /// La carpeta que se ve tiene fondo propio (la lista no pinta rayas encima).
    pub folder_bg: bool,
    /// Arrastrando lo seleccionado dentro de la ventana.
    pub in_drag: Option<dnd::InDrag>,
    /// Clic lento sobre un nombre: (pestaña, elemento, cuándo), para editarlo si no es doble clic.
    pub rename_click: Option<(u64, u32, PathBuf, Instant)>,
    /// Desde cuándo tiene la ventana el foco (el clic que la activa no edita nombres).
    focused_at: Instant,
    was_focused: bool,
    /// Demostración: arrastrando lo seleccionado sobre la carpeta con este nombre.
    demo_drag: Option<String>,
    /// Fotogramas hasta volver a pedir el material de fondo (cuando winit ya cambió el tema).
    pub backdrop_due: u8,
    /// Lince Mini a la vista (la ventana en pequeño, encima de todo).
    pub mini: Option<mini::Mini>,
    /// Tamaños de carpetas ya calculados.
    pub dir_sizes: HashMap<PathBuf, u64>,
    /// Hay un cálculo de tamaños en curso (se cancela si se pide otro).
    sizing: Option<Arc<std::sync::atomic::AtomicBool>>,
    pub palette: Option<palette::CommandPalette>,
    /// Fila de filtros visible.
    pub adv_search: bool,
    /// Modo de capturas para la documentación (solo con la variable LINCE_CAPTURAS).
    pub demo: Option<demo::Demo>,
    /// La barra de herramientas no cabe entera (ventana estrecha): se compacta.
    pub compact_bar: bool,
    /// El tamaño de los iconos cambió con Ctrl+rueda y falta guardarlo (se guarda al soltar Ctrl).
    pub icon_px_dirty: bool,
    /// Lo que se escribe en los campos «Contiene» y «Ruta» de la fila de filtros.
    pub adv_text: [String; 2],
    /// Vista doble: las dos pestañas (izquierda, derecha) y cuál tiene el foco.
    pub split: Option<[u64; 2]>,
    split_focus: usize,
    split_rects: Option<[(u64, egui::Rect); 2]>,
    split_hover: Option<Option<PathBuf>>,
    hwnd: Option<isize>,
    cols: columns::ColCache,
    /// Segundo plano: escondida, a punto de esconderse, o cerrando de verdad.
    bg: background::Bg,
    /// Fotogramas dibujados (para la traza del arranque).
    frames: u32,
}

/// El aspecto que piden los ajustes (estilo, claro u oscuro, acento, esquinas, cristal).
pub(crate) fn look_for(settings: &Settings) -> ui::Look {
    use crate::settings::{Backdrop, UiStyle};
    let style = settings.ui_style;
    let fallback = match style {
        UiStyle::Mac => [0, 122, 255],
        UiStyle::WinUi => [0, 103, 192],
        UiStyle::Material => [103, 80, 164],
    };
    let glass_ok = settings.backdrop != Backdrop::Off && crate::win::window::has_backdrop() && std::env::var_os("LINCE_SIN_CRISTAL").is_none();
    ui::Look {
        style,
        dark: settings.is_dark(),
        accent: settings.accent.or_else(crate::win::window::system_accent).unwrap_or(fallback),
        round: settings.roundness.clamp(0.0, 2.5),
        glass: glass_ok.then_some(settings.glass),
        stripes: settings.stripes.unwrap_or(style == UiStyle::Mac),
    }
}

/// Pide a Windows el material de detrás (o ninguno) y la cadena de intercambio que toca.
fn apply_backdrop(hwnd: isize, settings: &Settings, look: ui::Look) {
    use crate::settings::Backdrop;
    let kind = match (look.glass.is_some(), settings.backdrop) {
        (false, _) | (_, Backdrop::Off) => 0,
        (true, Backdrop::Mica) => 2,
        (true, Backdrop::Acrylic) => 3,
    };
    crate::gfx::TRANSLUCENT.store(kind != 0, std::sync::atomic::Ordering::Relaxed);
    crate::trace::mark(&format!("material de fondo {kind}"));
    crate::win::window::set_backdrop(hwnd, kind, look.dark);
}

impl ExplorerApp {
    /// Unos fotogramas después de cambiar el tema: el material otra vez, ya con el tema nuevo.
    pub(super) fn backdrop_tick(&mut self) {
        if self.backdrop_due == 0 {
            return;
        }
        self.backdrop_due -= 1;
        if self.backdrop_due == 0 {
            if let Some(h) = self.hwnd {
                apply_backdrop(h, &self.settings, look_for(&self.settings));
            }
        } else {
            self.ctx.request_repaint();
        }
    }

    /// Vuelve a calcular colores y formas tras cambiar algo de la apariencia.
    pub(super) fn apply_look(&mut self) {
        let look = look_for(&self.settings);
        self.pal = ui::apply_theme(&self.ctx, look);
        if let Some(h) = self.hwnd {
            apply_backdrop(h, &self.settings, look);
        }
        self.ctx.set_zoom_factor(self.settings.ui_scale.clamp(0.8, 1.5));
        // Que winit no le vuelva a poner a la ventana el tema de Windows (el material se tiñe así).
        self.ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if look.dark { egui::SystemTheme::Dark } else { egui::SystemTheme::Light }));
        self.backdrop_due = 3;
        self.ctx.request_repaint();
    }

    pub fn new(cc: &crate::gfx::CreationContext, settings: Settings, start: Option<PathBuf>, query: Option<String>) -> Self {
        spawn("limpiar temporales", crate::archive::clean_temp);
        let ctx = cc.egui_ctx.clone();
        crate::trace::mark("new: empieza");
        ui::setup_fonts(&ctx);
        crate::trace::mark("new: fuentes");
        let look = look_for(&settings);
        let pal = ui::apply_theme(&ctx, look);
        crate::win::material::configure(settings.material_icons, !settings.is_dark());
        crate::trace::mark("new: tema");
        let hwnd = cc.hwnd;
        if let Some(h) = hwnd {
            crate::win::window::round_corners(h);
            apply_backdrop(h, &settings, look);
        }
        ctx.set_zoom_factor(settings.ui_scale.clamp(0.8, 1.5));
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if look.dark { egui::SystemTheme::Dark } else { egui::SystemTheme::Light }));

        let (tx, rx) = unbounded();
        if let Some(h) = hwnd {
            let tx = tx.clone();
            let c = ctx.clone();
            crate::win::window::HOTKEY_MINI.store(settings.hotkey_mini, std::sync::atomic::Ordering::Relaxed);
            if settings.global_hotkey {
                crate::win::window::global_hotkey(h, move || {
                    let _ = tx.send(Msg::Hotkey);
                    c.request_repaint();
                });
            }
        }
        {
            let tx = tx.clone();
            let c = ctx.clone();
            let open = Arc::new(move |p: Option<PathBuf>| {
                // A la vista: delante ya. Escondida (segundo plano): primero se carga la carpeta y
                // se pinta, y luego se enseña (ver `background_logic`), sin pasar por lo de antes.
                if let Some(h) = hwnd
                    && crate::win::window::is_visible(h)
                {
                    crate::win::window::show(h);
                }
                let _ = tx.send(Msg::OpenExternal(p));
                c.request_repaint();
            });
            let o = open.clone();
            crate::win::instance::serve(move |p| o(p));
            // Win+E abre «Este equipo» aquí, como haría la clave del registro.
            crate::win::window::win_e_action(move || open(Some(PathBuf::from(places::COMPUTER))));
            crate::win::window::win_e_hook(crate::win::registry::win_e_on(crate::win::registry::CLASSES));
        }
        crate::search::service::set_sleep_minutes(settings.index_sleep_min);
        crate::search::service::set_live(settings.fast_index && crate::win::fastindex::installed());
        let c = ctx.clone();
        let icons = IconWorker::start(move || c.request_repaint());
        let c = ctx.clone();
        let preview = PreviewWorker::start(move || c.request_repaint());

        crate::trace::mark("new: hilos de iconos y vista previa");
        let index = settings.index_drives.then(|| Arc::new(start_index()));
        crate::trace::mark("new: índice");

        // Unidades: se consultan en un hilo (una unidad de red o un DVD pueden tardar).
        {
            let tx = tx.clone();
            let c = ctx.clone();
            std::thread::Builder::new()
                .name("unidades".into())
                .spawn(move || {
                    let mut last = Vec::<(char, u64)>::new();
                    loop {
                        let d = crate::win::drives::list();
                        let sig: Vec<(char, u64)> = d.iter().map(|x| (x.letter, x.free)).collect();
                        if sig != last {
                            last = sig;
                            if tx.send(Msg::Drives(d)).is_err() {
                                return;
                            }
                            c.request_repaint();
                        }
                        std::thread::sleep(Duration::from_secs(4));
                    }
                })
                .ok();
        }
        {
            // Los equipos de la red tardan (segundos): en su hilo, y se repite cada 3 minutos.
            let tx = tx.clone();
            let c = ctx.clone();
            std::thread::Builder::new()
                .name("red".into())
                .spawn(move || {
                    loop {
                        if tx.send(Msg::Computers(crate::win::network::computers())).is_err() {
                            return;
                        }
                        c.request_repaint();
                        std::thread::sleep(Duration::from_secs(180));
                    }
                })
                .ok();
        }

        let mut known: Vec<(&'static str, PathBuf)> = Vec::new();
        for (name, p) in [
            ("Escritorio", dirs::desktop_dir()),
            ("Descargas", dirs::download_dir()),
            ("Documentos", dirs::document_dir()),
            ("Imágenes", dirs::picture_dir()),
            ("Música", dirs::audio_dir()),
            ("Vídeos", dirs::video_dir()),
            ("Carpeta personal", dirs::home_dir()),
        ] {
            if let Some(p) = p {
                known.push((name, p));
            }
        }

        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from(r"C:\"));
        let mut app = ExplorerApp {
            tabs: Vec::new(),
            active: 0,
            next_id: 1,
            tx,
            rx,
            ctx,
            icons,
            icon_cache: HashMap::new(),
            thumbs: 0,
            thumbs_checked: 0,
            tags: {
                crate::identity::load();
                Tags::load()
            },
            pal,
            grid_cols: 1,
            preview,
            pv: HashMap::new(),
            quicklook: false,
            player: None,
            player_failed: None,
            look_diff: None,
            hover: None,
            type_names: HashMap::new(),
            icon_store: HashMap::new(),
            icon_store_dirty: false,
            drives: Vec::new(),
            computers: Vec::new(),
            mft_running: false,
            compare: None,
            sync: None,
            index,
            address_edit: None,
            tab_rename: None,
            focus_address: false,
            addr_sel: None,
            addr_dir: None,
            focus_search: false,
            rename: None,
            confirm_delete: None,
            status: None,
            cut: HashSet::new(),
            search_due: None,
            typeahead: (String::new(), Instant::now()),
            known,
            show_about: false,
            diskmap: None,
            dupes: None,
            phone: Default::default(),
            prefs: Default::default(),
            keymap: keymap::Keymap::default(),
            pack: None,
            pw: None,
            ops: {
                let c = cc.egui_ctx.clone();
                crate::ops::Queue::new(move || c.request_repaint())
            },
            ops_seen: HashSet::new(),
            ops_open: true,
            undo: Vec::new(),
            redo: Vec::new(),
            undo_busy: false,
            drag_echo: None,
            bulk: None,
            dir_sizes: HashMap::new(),
            sizing: None,
            palette: None,
            adv_search: false,
            demo: demo::Demo::from_env(),
            compact_bar: false,
            icon_px_dirty: false,
            adv_text: Default::default(),
            split: None,
            split_focus: 0,
            split_rects: None,
            split_hover: None,
            hwnd,
            cols: Default::default(),
            bg: Default::default(),
            frames: 0,
            trash_confirm: None,
            trash_purge: None,
            shelf: shelf::Shelf { items: shelf::load(), ..Default::default() },
            rules_dlg: None,
            rule_watch: None,
            versions: None,
            vault_new: None,
            organize: None,
            smart: Default::default(),
            folder_bg: false,
            in_drag: None,
            rename_click: None,
            focused_at: Instant::now(),
            was_focused: false,
            demo_drag: None,
            backdrop_due: 3,
            mini: None,
            settings,
        };
        app.restart_rules();
        app.load_icon_cache();
        app.keymap = keymap::Keymap::new(&app.settings.shortcuts);
        crate::trace::mark("new: iconos guardados");
        let mut paths: Vec<PathBuf> = Vec::new();
        let mut infos: Vec<crate::settings::TabInfo> = Vec::new();
        for (k, p) in app.settings.tabs.iter().enumerate().filter(|(_, p)| p.is_dir() || crate::archive::split(p).is_some() || places::is_place(p)) {
            if !paths.iter().any(|q| q.as_os_str().eq_ignore_ascii_case(p.as_os_str())) {
                paths.push(p.clone());
                infos.push(app.settings.tab_info.get(k).cloned().unwrap_or_default());
            }
        }
        let mut active = app.settings.active_tab.min(paths.len().saturating_sub(1));
        let mut select: Option<String> = None;
        if let Some(s) = start {
            let s = if s.is_file() || crate::archive::is_inner_file(&s) {
                select = s.file_name().map(|n| n.to_string_lossy().into_owned());
                s.parent().map(Path::to_path_buf).unwrap_or(s)
            } else {
                s
            };
            // Si ya estaba entre las pestañas guardadas, se usa esa.
            match paths.iter().position(|p| p.as_os_str().eq_ignore_ascii_case(s.as_os_str())) {
                Some(i) => active = i,
                None => {
                    paths.push(s);
                    active = paths.len() - 1;
                }
            }
        }
        if paths.is_empty() {
            paths.push(home);
        }
        for (k, p) in paths.into_iter().enumerate() {
            let i = app.add_tab(p);
            if let Some(info) = infos.get(k) {
                app.tabs[i].pinned = info.pinned;
                app.tabs[i].label = info.label.clone();
            }
        }
        app.active = active;
        // Las fijadas, siempre al principio.
        let active_id = app.tabs[app.active].id;
        app.tabs.sort_by_key(|t| !t.pinned);
        app.active = app.tabs.iter().position(|t| t.id == active_id).unwrap_or(0);
        if let Some(n) = select {
            app.tab_mut().reselect = vec![n];
        }
        match query {
            Some(q) if !q.trim().is_empty() => {
                app.tab_mut().filter = q;
                app.run_search();
            }
            _ => app.load(app.active),
        }
        app
    }

    pub fn tab(&self) -> &Tab {
        &self.tabs[self.active]
    }
    pub fn tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    fn add_tab(&mut self, path: PathBuf) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(Tab::new(id, path, self.settings.sort, self.settings.view));
        self.tabs.len() - 1
    }

    pub fn notify(&mut self, msg: impl Into<String>, error: bool) {
        self.status = Some((msg.into(), error, Instant::now()));
    }

    // --- Iconos ---

    pub fn icon(&mut self, key: &IconKey) -> Option<egui::TextureId> {
        icon_lookup(&mut self.icon_cache, &self.icons, key.clone(), IconSize::Small, None)
    }

    // --- Mensajes de los hilos ---

    /// Los iconos guardados la última vez: la primera imagen ya sale con ellos. Se piden igual al
    /// shell, por si cambiaron.
    fn load_icon_cache(&mut self) {
        for d in crate::win::icons::load_cache() {
            self.icons.request(IconReq { key: d.key.clone(), size: d.icon_size, sample: None });
            self.add_icon(d, false);
        }
    }

    fn save_icon_cache(&mut self) {
        if std::mem::take(&mut self.icon_store_dirty) {
            crate::win::icons::save_cache(self.icon_store.values());
        }
    }

    fn add_icon(&mut self, d: IconData, from_shell: bool) {
        let cacheable = crate::win::icons::cacheable(&d);
        if cacheable
            && let Some(old) = self.icon_store.get(&(d.key.clone(), d.icon_size))
            && old.rgba == d.rgba
            && old.size == d.size
            && old.type_name == d.type_name
            && self.icon_cache.contains_key(&(d.key.clone(), d.icon_size))
        {
            // El mismo que ya está: nada que cambiar en pantalla.
            return;
        }
        if let IconKey::Ext(e) = &d.key
            && d.icon_size == IconSize::Small
        {
            self.type_names.insert(e.clone(), d.type_name.clone());
        }
        let img = if d.premultiplied {
            egui::ColorImage::from_rgba_premultiplied(d.size, &d.rgba)
        } else {
            egui::ColorImage::from_rgba_unmultiplied(d.size, &d.rgba)
        };
        let opts = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
        let t = self.ctx.load_texture(format!("{:?}{:?}", d.key, d.icon_size), img, opts);
        if matches!(d.key, IconKey::Thumb(_)) {
            self.thumbs += 1;
        }
        self.icon_cache.insert((d.key.clone(), d.icon_size), Some(t));
        if cacheable {
            self.icon_store_dirty |= from_shell;
            self.icon_store.insert((d.key.clone(), d.icon_size), d);
        }
    }

    fn pump(&mut self) {
        while let Ok(d) = self.icons.rx.try_recv() {
            self.add_icon(d, true);
        }
        // Las miniaturas ocupan memoria de vídeo (64 KB cada una; 800 son unos 50 MB): pasado un tope se tiran las
        // que no son de la carpeta que se ve; se vuelven a pedir si hacen falta.
        // Solo cuando llegan nuevas: una carpeta con más fotos que el tope no debe repetir esto
        // en cada fotograma.
        if self.thumbs > 800 && self.thumbs != self.thumbs_checked {
            let here = self.tabs[self.active].path.clone();
            self.icon_cache.retain(|(k, _), _| match k {
                IconKey::Thumb(p) => p.parent() == Some(here.as_path()),
                _ => true,
            });
            self.thumbs = self.icon_cache.keys().filter(|(k, _)| matches!(k, IconKey::Thumb(_))).count();
            self.thumbs_checked = self.thumbs;
        }
        while let Ok(m) = self.preview.rx.try_recv() {
            self.on_preview(m);
        }
        // Lotes con un tope por fotograma: la ventana sigue respondiendo aunque lleguen miles.
        let deadline = Instant::now() + Duration::from_millis(12);
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Batch { tab, generation, mut items } => {
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab && t.generation == generation) {
                        if !self.dir_sizes.is_empty() {
                            for it in items.iter_mut().filter(|it| it.entry.is_dir()) {
                                let p = it.parent.as_deref().unwrap_or(&t.path).join(&*it.entry.name);
                                if let Some(&n) = self.dir_sizes.get(&p) {
                                    it.entry.size = n;
                                }
                            }
                        }
                        t.add_batch(items);
                    }
                }
                Msg::Done { tab, generation, result } => {
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab && t.generation == generation) {
                        // Un comprimido cifrado: se pide la contraseña y se vuelve a leer.
                        let pw = match &result {
                            Err(e) if t.in_archive && crate::archive::needs_password(e) => crate::archive::split(&t.path).map(|(a, _)| (a, e == crate::archive::WRONG_PASSWORD)),
                            _ => None,
                        };
                        let id = t.id;
                        let t0 = Instant::now();
                        t.finish(result);
                        if crate::trace::on() {
                            crate::trace::mark(&format!("listado: {} elementos en {:?}, ordenar {:?}", t.items.len(), t.took.unwrap_or_default(), t0.elapsed()));
                        }
                        if let Some((a, wrong)) = pw {
                            let i = self.tabs.iter().position(|t| t.id == id).unwrap_or(self.active);
                            self.active = i;
                            self.ask_password(a, Action::Refresh, wrong);
                        }
                    }
                }
                Msg::NeedPassword(archive, retry, wrong) => self.ask_password(archive, retry, wrong),
                Msg::SearchInfo { tab, generation, indexed: ix, note } => {
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab && t.generation == generation) {
                        if let Mode::Search { indexed, .. } = &mut t.mode {
                            *indexed = ix;
                        }
                        if let Some(n) = note {
                            t.search_note = Some(n.into());
                        }
                    }
                }
                Msg::FsChanged(tab) => {
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab)
                        && !t.is_search()
                        && t.reload_at.is_none()
                    {
                        // Se agrupan: una copia de 1.000 archivos no recarga 1.000 veces.
                        t.reload_at = Some(Instant::now() + Duration::from_millis(250));
                    }
                }
                Msg::Drives(d) => self.drives = d,
                Msg::Computers(c) => self.computers = c,
                Msg::CompareContent(d, n) => self.compare_content_done(d, n),
                Msg::SyncPlan(g, p) => self.sync_planned(g, p),
                Msg::ArchiveEdited(a, sel) => self.archive_edited(a, sel),
                Msg::TrashList { tab, generation, list } => self.trash_listed(tab, generation, list),
                Msg::TrashChanged(r) => self.trash_changed(r),
                Msg::MftDone(r) => {
                    self.mft_running = false;
                    // El servicio vuelve a arrancar y carga lo que dejó el ayudante.
                    self.set_index(true);
                    match r {
                        Ok(s) => {
                            let first = s.lines().next().unwrap_or("").to_string();
                            self.prefs.note = Some(s.trim().to_string());
                            self.notify(format!("Índice desde la MFT listo · {first}"), false);
                        }
                        Err(e) => self.notify(format!("No se pudo indexar con la MFT: {e}"), true),
                    }
                }
                Msg::FastIndexDone(on, r, index_after) => {
                    self.mft_running = false;
                    let ok = r.is_ok();
                    if ok || !on {
                        self.settings.fast_index = on && ok;
                    }
                    crate::search::service::set_live(self.settings.fast_index && crate::win::fastindex::installed());
                    // El servicio vuelve a arrancar con el modo elegido (y carga los índices nuevos).
                    if index_after {
                        self.set_index(true);
                    } else {
                        self.settings.save();
                    }
                    match (on, r) {
                        (true, Ok(s)) => {
                            self.prefs.note = Some(s.trim().to_string());
                            self.notify("Índice rápido activado: MFT + diario USN", false);
                        }
                        (true, Err(e)) => self.notify(format!("No se pudo activar el índice rápido: {e}"), true),
                        (false, Ok(_)) => self.notify("Índice rápido desactivado", false),
                        (false, Err(e)) => self.notify(format!("No se pudo quitar el ayudante del índice rápido: {e}"), true),
                    }
                }
                Msg::OpDone(r) => {
                    reconcile_identity(self.ctx.clone());
                    if let Err(e) = r {
                        self.notify(e, true);
                    }
                }
                Msg::Info(s) => self.notify(s, false),
                Msg::RuleDone(r) => self.rule_done(r),
                Msg::RulesApplied(r) => self.rules_applied(r),
                Msg::Versions(file, list, any) => {
                    if let Some(d) = self.versions.as_mut().filter(|d| d.file == file) {
                        d.list = Some(list);
                        d.any_source = any;
                    }
                }
                Msg::VersionDone(r, restored) => self.version_done(r, restored),
                Msg::VaultCreated(r) => self.vault_created(r),
                Msg::Organized(done, errors) => self.organized(done, errors),
                Msg::ImagesDone(done, errors) => self.images_done(done, errors),
                Msg::ExtractedHere(a, r) => self.extracted_here(a, r),
                Msg::Verified(a, r) => self.verified(a, r),
                Msg::Git(dir, st, diff) => self.git_loaded(dir, st, diff),
                Msg::MiniFiles(q, files) => self.mini_files(q, files),
                Msg::MiniListing(dir, items) => self.mini_listing(dir, items),
                Msg::Undoable(op) => {
                    self.select_after(&op.result_paths(true));
                    self.record(op);
                }
                Msg::DirSize(p, n) => {
                    for t in self.tabs.iter_mut() {
                        let Some(i) = t.items.iter().position(|it| it.entry.is_dir() && it.parent.as_deref().unwrap_or(&t.path) == p.parent().unwrap_or(&p) && Some(&*it.entry.name) == p.file_name().and_then(|f| f.to_str())) else { continue };
                        t.items[i].entry.size = n;
                        if t.sort.0 == SortCol::Size && t.resort_at.is_none() {
                            t.resort_at = Some(Instant::now() + Duration::from_millis(150));
                        }
                    }
                    self.dir_sizes.insert(p, n);
                }
                Msg::ColumnList(dir, items) => self.cols.put(dir, items),
                Msg::OpenExternal(p) => {
                    if self.bg.hidden.is_some() {
                        self.open_from_background(p);
                        continue;
                    }
                    if let Some(p) = p {
                        let file = p.is_file() || crate::archive::is_inner_file(&p);
                        let dir = if file { p.parent().map(Path::to_path_buf).unwrap_or(p.clone()) } else { p.clone() };
                        self.apply(Action::NewTabAt(dir));
                        if file && let Some(n) = p.file_name() {
                            self.tab_mut().reselect = vec![n.to_string_lossy().into_owned()];
                        }
                    }
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    if let Some(h) = self.hwnd {
                        crate::win::window::bring_to_front(h);
                    }
                }
                Msg::Hotkey if self.settings.hotkey_mini => self.toggle_mini(),
                Msg::Hotkey => {
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    if self.palette.is_none() {
                        self.open_palette("");
                    }
                }
                Msg::PaletteFiles(q, files) => {
                    if let Some(p) = self.palette.as_mut() {
                        p.searching = false;
                        p.files_for = q;
                        p.files = files;
                    }
                }
                Msg::DirSizesDone(n) => {
                    self.sizing = None;
                    self.notify(format!("Tamaño de {n} carpeta(s) calculado"), false);
                }
                Msg::DupesRemoved(paths, r) => {
                    if let Some(d) = self.dupes.as_mut() {
                        d.removing = None;
                        if r.is_ok() {
                            d.removed(&paths.iter().cloned().collect());
                        }
                    }
                    match r {
                        Ok(()) => self.notify(format!("{} duplicado(s) enviados a la Papelera", paths.len()), false),
                        Err(e) => self.notify(e, true),
                    }
                }
                Msg::UndoDone(op, redo, r) => {
                    self.undo_busy = false;
                    match r {
                        Ok(()) => {
                            let verb = if redo { "Rehecho" } else { "Deshecho" };
                            self.notify(format!("{verb}: {}", op.describe()), false);
                            self.select_after(&op.result_paths(redo));
                            if redo { self.undo.push(op) } else { self.redo.push(op) }
                        }
                        Err(e) => self.notify(e, true),
                    }
                }
            }
            if Instant::now() > deadline {
                self.ctx.request_repaint();
                break;
            }
        }
        // Las pestañas restauradas se cargan la primera vez que se ven (la activa o un lado de la
        // vista doble), no todas al abrir.
        let visible: Vec<u64> = match self.split {
            Some(pair) => pair.to_vec(),
            None => vec![self.tab().id],
        };
        for id in visible {
            if let Some(i) = self.tabs.iter().position(|t| t.id == id)
                && self.tabs[i].generation == 0
                && !self.tabs[i].loading
            {
                self.load(i);
            }
        }
        for i in 0..self.tabs.len() {
            self.tabs[i].tick();
            if self.tabs[i].reload_at.is_some_and(|t| Instant::now() >= t) && self.rename.is_none() {
                if self.tabs[i].reselect.is_empty() {
                    self.tabs[i].reselect = self.tabs[i]
                    .selected
                    .iter()
                    .map(|&k| self.tabs[i].items[k as usize].entry.name.to_string())
                    .collect();
                }
                self.load(i);
            }
        }
        if self.search_due.is_some_and(|t| Instant::now() >= t) {
            self.search_due = None;
            self.run_search();
        }
    }

    // --- Vista previa ---

    fn on_preview(&mut self, m: PreviewMsg) {
        let opts = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
        let ctx = self.ctx.clone();
        let tex = |name: String, f: crate::win::preview::Frame| ctx.load_texture(name, egui::ColorImage::from_rgba_unmultiplied(f.size, &f.rgba), opts);
        let (slot, path) = match &m {
            PreviewMsg::Image { slot, path, .. }
            | PreviewMsg::Frame { slot, path, .. }
            | PreviewMsg::Page { slot, path, .. }
            | PreviewMsg::Duration { slot, path, .. }
            | PreviewMsg::Text { slot, path, .. }
            | PreviewMsg::Props { slot, path, .. }
            | PreviewMsg::Done { slot, path } => (*slot, path.clone()),
        };
        let Some(st) = self.pv.get_mut(&slot).filter(|st| st.path == path) else { return };
        match m {
            PreviewMsg::Image { frame, .. } => st.image = Some(tex(format!("previa {slot:?}"), frame)),
            PreviewMsg::Frame { index, total, frame, .. } => {
                if st.frames.len() < total {
                    st.frames.resize_with(total, || None);
                }
                if index < st.frames.len() {
                    st.frames[index] = Some(tex(format!("fotograma {slot:?} {index}"), frame));
                }
            }
            PreviewMsg::Page { index, total, frame, .. } => {
                if st.pages.len() < total {
                    st.pages.resize_with(total, || None);
                }
                if index < st.pages.len() {
                    st.pages[index] = Some(tex(format!("página {slot:?} {index}"), frame));
                }
            }
            PreviewMsg::Duration { ms, .. } => st.duration_ms = Some(ms),
            PreviewMsg::Text { text, .. } => st.text = Some(text),
            PreviewMsg::Props { props, .. } => st.props = props,
            PreviewMsg::Done { .. } => st.loading = false,
        }
    }

    /// El elemento que se previsualiza: el del cursor si está seleccionado, o el único seleccionado.
    pub fn preview_target(&self) -> Option<(PathBuf, bool)> {
        let t = self.tab();
        let i = t.cursor.filter(|c| t.selected.contains(c)).or_else(|| (t.selected.len() == 1).then(|| *t.selected.iter().next().unwrap()))?;
        Some((t.item_path(i), t.items[i as usize].entry.is_dir()))
    }

    /// Pide la vista previa de `target` para un hueco si no es la que ya tiene.
    pub fn want_preview(&mut self, slot: Slot, target: Option<(PathBuf, bool)>) {
        let Some((path, is_dir)) = target else {
            if self.pv.remove(&slot).is_some() {
                self.preview.cancel(slot);
            }
            return;
        };
        if self.pv.get(&slot).is_some_and(|st| st.path == path) {
            return;
        }
        let ext = crate::core::entry::ext_of(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        let video = crate::win::preview::is_video(&ext);
        self.pv.insert(
            slot,
            PvState { path: path.clone(), image: None, frames: Vec::new(), pages: Vec::new(), duration_ms: None, text: None, props: Vec::new(), loading: !is_dir, since: Instant::now() },
        );
        if is_dir {
            // De una carpeta solo se pide lo que tiene dentro (el icono ya está).
            if slot == Slot::Hover {
                self.preview.cancel(slot);
            } else {
                self.preview.request(PreviewReq { slot, path, image_px: 0, frames: 0, frame_px: 0, text: true, props: false });
            }
            return;
        }
        let (image_px, frames, frame_px) = match slot {
            Slot::Panel => (720, if video { 16 } else { 0 }, 560),
            Slot::Look => (1600, if video { 24 } else { 0 }, 1280),
            Slot::Look2 => (1200, if video { 8 } else { 0 }, 960),
            Slot::Hover => (0, 10, 320),
        };
        self.preview.request(PreviewReq { slot, path, image_px, frames, frame_px, text: slot != Slot::Hover, props: slot != Slot::Hover });
    }

    // --- Listado y búsqueda ---

    pub fn load(&mut self, ti: usize) {
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let hidden = self.settings.show_hidden;
        let index = self.index.clone();
        let tab = &mut self.tabs[ti];
        let (generation, cancel) = tab.begin();
        let id = tab.id;
        let path = tab.path.clone();
        tab.in_archive = !path.is_dir() && crate::archive::split(&path).is_some();
        match tab.mode.clone() {
            Mode::Computer => {
                tab.watcher = None;
                tab.finish(Ok(0));
            }
            Mode::Trash => self.load_trash(ti),
            Mode::Folder if tab.in_archive => {
                // Dentro de un comprimido: se lee su índice (en caché tras la primera vez).
                tab.watcher = None;
                spawn("listar comprimido", move || {
                    let (archive, inner) = crate::archive::split(&path).unwrap();
                    let r = crate::archive::list_dir(&archive, &inner).map(|entries| {
                        let n = entries.len();
                        let items: Vec<Item> = entries
                            .into_iter()
                            .filter(|e| hidden || !e.name.starts_with('.'))
                            .map(|entry| Item { entry, parent: None })
                            .collect();
                        let _ = tx.send(Msg::Batch { tab: id, generation, items });
                        n
                    });
                    let _ = tx.send(Msg::Done { tab: id, generation, result: r });
                    ctx.request_repaint();
                });
            }
            Mode::Folder if crate::win::network::server_of(&path).is_some() => {
                // `\\equipo`: sus carpetas compartidas, como subcarpetas.
                tab.watcher = None;
                let server = crate::win::network::server_of(&path).unwrap();
                spawn("recursos de red", move || {
                    let r = crate::win::network::shares(&server).map(|v| {
                        let n = v.len();
                        let items: Vec<Item> = v
                            .into_iter()
                            .map(|(name, _)| Item { entry: Entry { name: name.into(), size: 0, modified: 0, attrs: crate::core::entry::ATTR_DIRECTORY }, parent: None })
                            .collect();
                        let _ = tx.send(Msg::Batch { tab: id, generation, items });
                        n
                    });
                    let _ = tx.send(Msg::Done { tab: id, generation, result: r });
                    ctx.request_repaint();
                });
            }
            Mode::Folder => {
                tab.watcher = watch_folder(&path, id, tx.clone(), ctx.clone());
                spawn("listar", move || {
                    crate::trace::mark("listar: empieza");
                    let mut send = |batch: Vec<Entry>| {
                        let items: Vec<Item> = batch
                            .into_iter()
                            // Como el Finder, los nombres que empiezan por punto también son ocultos.
                            .filter(|e| hidden || !(e.is_hidden() || e.name.starts_with('.')))
                            .map(|entry| Item { entry, parent: None })
                            .collect();
                        let _ = tx.send(Msg::Batch { tab: id, generation, items });
                        ctx.request_repaint();
                    };
                    let r = listing::list_dir(&path, 1500, &cancel, &mut send).map_err(|e| e.to_string());
                    crate::trace::mark("listar: termina");
                    let _ = tx.send(Msg::Done { tab: id, generation, result: r });
                    ctx.request_repaint();
                });
            }
            Mode::Tag(tag) => {
                tab.watcher = None;
                let paths = self.tags.with_tag(tag);
                spawn("etiqueta", move || {
                    let items: Vec<Item> = paths
                        .par_iter()
                        .filter_map(|p| {
                            let entry = listing::stat(p)?;
                            Some(Item { entry, parent: p.parent().map(Arc::from) })
                        })
                        .collect();
                    let n = items.len();
                    let _ = tx.send(Msg::Batch { tab: id, generation, items });
                    let _ = tx.send(Msg::Done { tab: id, generation, result: Ok(n) });
                    ctx.request_repaint();
                });
            }
            Mode::Search { query, everywhere, .. } => {
                tab.watcher = None;
                let Some(q) = Query::parse(&query) else {
                    tab.finish(Ok(0));
                    return;
                };
                tab.search_note = (!q.errors.is_empty()).then(|| format!("No se entiende: {}", q.errors.join(", ")));
                if tab.in_archive && !everywhere {
                    let recursive = self.settings.scope != Scope::ThisFolder;
                    spawn("buscar en comprimido", move || {
                        let (archive, inner) = crate::archive::split(&path).unwrap();
                        let r = crate::archive::walk(&archive, &inner, recursive).map(|all| {
                            let m = &q.name;
                            let mut parents: HashMap<PathBuf, Arc<Path>> = HashMap::new();
                            let items: Vec<Item> = all
                                .into_iter()
                                .filter(|(dir, e)| {
                                    m.matches_kind(&e.name, e.is_dir()) && q.matches_meta(e) && q.matches_path(&dir.join(&*e.name))
                                })
                                .take(MAX_RESULTS)
                                .map(|(dir, entry)| {
                                    let parent = parents.entry(dir.clone()).or_insert_with(|| Arc::from(dir.as_path())).clone();
                                    Item { entry, parent: Some(parent) }
                                })
                                .collect();
                            let n = items.len();
                            let _ = tx.send(Msg::Batch { tab: id, generation, items });
                            n
                        });
                        let _ = tx.send(Msg::Done { tab: id, generation, result: r });
                        ctx.request_repaint();
                    });
                    return;
                }
                spawn("buscar", move || {
                    let out = crate::search::advanced::run(&q, index.as_deref(), &path, everywhere, hidden, MAX_RESULTS, &cancel, |batch| {
                        let items = batch.into_iter().map(|f| Item { entry: f.entry, parent: Some(f.parent) }).collect();
                        let _ = tx.send(Msg::Batch { tab: id, generation, items });
                        ctx.request_repaint();
                    });
                    let _ = tx.send(Msg::SearchInfo { tab: id, generation, indexed: out.indexed, note: out.note });
                    let _ = tx.send(Msg::Done { tab: id, generation, result: Ok(out.found) });
                    ctx.request_repaint();
                });
            }
        }
    }

    pub fn navigate(&mut self, path: PathBuf) {
        let path = normalize(&path);
        if self.showing_disk_map() {
            self.diskmap = None;
        }
        if self.showing_dupes() {
            self.dupes = None;
        }
        self.remember_recent(&path);
        let t = self.tab_mut();
        if t.path != path {
            t.back.push(t.path.clone());
            t.fwd.clear();
        }
        t.mode = places::mode_for(&path);
        t.path = path;
        t.filter.clear();
        t.sort = t.folder_sort;
        t.reselect.clear();
        // Un equipo de la red visitado queda en la sección «Red».
        if let Some(s) = crate::win::network::server_in(&t.path)
            && !self.settings.servers.iter().any(|x| x.eq_ignore_ascii_case(&s))
        {
            self.settings.servers.push(s);
            self.settings.save();
        }
        self.address_edit = None;
        self.rename = None;
        self.search_due = None;
        self.load(self.active);
    }

    fn go_back(&mut self) {
        let t = self.tab_mut();
        if matches!(t.mode, Mode::Search { .. } | Mode::Tag(_)) {
            self.clear_search();
            return;
        }
        if let Some(p) = t.back.pop() {
            let cur = std::mem::replace(&mut t.path, p);
            t.mode = places::mode_for(&t.path);
            t.reselect = child_name(&t.path, &cur).into_iter().collect();
            t.fwd.push(cur);
            t.filter.clear();
            self.load(self.active);
        }
    }

    fn go_forward(&mut self) {
        let t = self.tab_mut();
        if let Some(p) = t.fwd.pop() {
            let cur = std::mem::replace(&mut t.path, p);
            t.back.push(cur);
            t.mode = places::mode_for(&t.path);
            t.filter.clear();
            t.reselect.clear();
            self.load(self.active);
        }
    }

    fn go_up(&mut self) {
        let t = self.tab();
        let cur = t.path.clone();
        // De `\\equipo\recurso` se sube a `\\equipo` (sus carpetas compartidas).
        let unc_up = || match cur.components().next() {
            Some(std::path::Component::Prefix(x)) if cur.parent().is_none() => match x.kind() {
                std::path::Prefix::UNC(server, _) => Some(PathBuf::from(format!(r"\\{}", server.to_string_lossy()))),
                _ => None,
            },
            _ => None,
        };
        if let Some(parent) = cur.parent().map(Path::to_path_buf).or_else(unc_up) {
            self.navigate(parent);
            if let Some(n) = cur.file_name() {
                self.tab_mut().reselect = vec![n.to_string_lossy().into_owned()];
            }
        }
    }

    pub fn run_search(&mut self) {
        let everywhere = self.settings.scope == Scope::Everywhere;
        let covered = self.covered();
        let t = self.tab_mut();
        let q = t.filter.trim().to_string();
        if q.is_empty() {
            self.clear_search();
            return;
        }
        if !t.is_search() {
            t.folder_sort = t.sort;
            t.sort = (SortCol::Relevance, true);
        }
        // Con filtro de fecha o tamaño, lo más reciente o lo más grande primero (si no se eligió otro orden).
        if matches!(t.sort.0, SortCol::Relevance | SortCol::Modified | SortCol::Size) {
            let parsed = Query::parse(&q);
            t.sort = match parsed {
                Some(p) if p.date.is_some() => (SortCol::Modified, false),
                Some(p) if p.size.is_some() => (SortCol::Size, false),
                _ => (SortCol::Relevance, true),
            };
        }
        t.mode = Mode::Search { query: q, indexed: covered, everywhere };
        t.reselect.clear();
        self.load(self.active);
    }

    /// Busca ya con el texto actual (sin esperar a que se deje de escribir).
    pub fn search_now(&mut self) {
        if self.tab().filter.trim().is_empty() {
            self.clear_search();
        } else if self.settings.scope != Scope::ThisFolder {
            self.run_search();
        } else {
            let t = self.tab_mut();
            if t.is_search() {
                t.mode = places::mode_for(&t.path);
                t.sort = t.folder_sort;
                let f = std::mem::take(&mut t.filter);
                self.load(self.active);
                self.tab_mut().filter = f;
            }
            self.tab_mut().apply_filter();
        }
    }

    pub fn clear_search(&mut self) {
        self.search_due = None;
        let t = self.tab_mut();
        t.filter.clear();
        if t.is_search() {
            t.mode = places::mode_for(&t.path);
            t.sort = t.folder_sort;
            self.load(self.active);
        } else {
            t.apply_filter();
        }
    }

    /// El texto de búsqueda cambió.
    pub fn filter_changed(&mut self) {
        let covered = self.covered();
        let scope = self.settings.scope;
        let t = self.tab_mut();
        if t.filter.trim().is_empty() {
            self.clear_search();
            return;
        }
        if scope != Scope::ThisFolder && covered {
            // Con índice, se busca mientras se escribe (tras una pausa breve).
            self.search_due = Some(Instant::now() + Duration::from_millis(140));
        } else if !t.is_search() {
            t.apply_filter();
        }
    }

    /// ¿La búsqueda con el alcance elegido puede usar el índice?
    pub fn covered(&self) -> bool {
        match (&self.index, self.settings.scope) {
            (Some(s), Scope::Everywhere) => s.any_ready(),
            (Some(s), _) => s.covers(&self.tab().path),
            (None, _) => false,
        }
    }

    // --- Acciones ---

    pub fn apply(&mut self, a: Action) {
        if self.trash_action(&a) {
            return;
        }
        if self.blocked_in_archive(&a) {
            let msg = if crate::archive::split(&self.tab().path).is_some_and(|(a, _)| crate::archive::edit::editable(&a)) {
                "Dentro de un comprimido se puede pegar, crear carpetas, cambiar nombres y eliminar; no cortar ni comprimir"
            } else {
                "Este formato de comprimido es de solo lectura (RAR, ISO…): puedes abrir, copiar y extraer"
            };
            self.notify(msg, false);
            return;
        }
        match a {
            Action::Navigate(p) => self.navigate(p),
            Action::DiskMapHere => self.apply(Action::DiskMap(self.tab().path.clone())),
            Action::FindDuplicatesHere => self.apply(Action::FindDuplicates(self.tab().path.clone())),
            Action::FindDuplicates(p) => {
                if !p.is_dir() {
                    self.notify("Los duplicados se buscan en una carpeta del disco", false);
                } else {
                    self.open_dupes(p, true);
                }
            }
            Action::PhoneReceive => self.phone.open = true,
            Action::Settings => self.prefs.open = true,
            Action::Quit => self.quit(),
            Action::TrashRestore | Action::TrashEmpty => {}
            Action::CompressDialog => self.pack_dialog(),
            Action::SyncSides => self.open_sync(),
            Action::Compare => {
                if self.compare.is_some() {
                    self.compare = None;
                } else {
                    self.start_compare();
                }
            }
            Action::ToOtherSide(mv) => {
                let Some(pair) = self.split else {
                    self.notify("Abre la vista doble (Ctrl+D) para copiar al otro lado", false);
                    return;
                };
                let other = pair[1 - self.split_focus];
                let Some(dest) = self.tabs.iter().find(|t| t.id == other).filter(|t| !t.is_search()).map(|t| t.path.clone()) else { return };
                let paths = self.tab().selected_paths();
                if paths.is_empty() || crate::archive::is_inside(&dest) {
                    return;
                }
                self.ops.push(if mv { crate::ops::Kind::Move } else { crate::ops::Kind::Copy }, paths, dest);
            }
            Action::FastIndex(on) => {
                if self.mft_running {
                    return;
                }
                self.mft_running = true;
                // Con el índice rápido se indexa siempre; al quitarlo, se deja como estaba.
                let index_after = on || self.settings.index_drives;
                // El servicio se para para que no pise los archivos mientras el ayudante escribe.
                self.set_index(false);
                self.notify(if on { "Activando el índice rápido (Windows pedirá permiso)…" } else { "Quitando el índice rápido (Windows pedirá permiso)…" }, false);
                let tx = self.tx.clone();
                let ctx = self.ctx.clone();
                spawn("indice rapido", move || {
                    let dir = crate::settings::index_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    let r = if on {
                        let _ = std::fs::remove_file(dir.join("mft.log"));
                        crate::win::shell::run_self_elevated(&format!("--activar-indice-rapido \"{}\"", dir.display())).and_then(|code| {
                            let log = std::fs::read_to_string(dir.join("mft.log")).unwrap_or_default().replace("-- fin --", "");
                            let log = log.trim().to_string();
                            // Puesto el ayudante (aunque alguna unidad no se pudiera leer) vale.
                            if code == 0 || (code == 1 && crate::win::fastindex::installed()) {
                                Ok(log)
                            } else {
                                Err(if log.is_empty() { format!("el ayudante terminó con {code}") } else { log.replace('\n', " · ") })
                            }
                        })
                    } else {
                        crate::win::shell::run_self_elevated("--desactivar-indice-rapido").and_then(|code| if code == 0 { Ok(String::new()) } else { Err(format!("el ayudante terminó con {code}")) })
                    };
                    let _ = tx.send(Msg::FastIndexDone(on, r, index_after));
                    ctx.request_repaint();
                });
            }
            Action::MftIndex => {
                if self.mft_running {
                    return;
                }
                self.mft_running = true;
                // El servicio se para para que no pise los archivos mientras el ayudante escribe.
                self.set_index(false);
                self.notify("Indexando desde la MFT (Windows pedirá permiso)…", false);
                let tx = self.tx.clone();
                let ctx = self.ctx.clone();
                spawn("mft", move || {
                    // Con el índice rápido, el ayudante ya tiene permiso: no se pregunta nada.
                    if crate::win::fastindex::installed() {
                        let roots: Vec<PathBuf> = crate::win::drives::list()
                            .into_iter()
                            .filter(|d| d.kind == crate::win::drives::DriveKind::Fixed && d.total > 0)
                            .map(|d| d.root)
                            .collect();
                        if let Ok(s) = crate::win::fastindex::run(&crate::settings::index_dir(), &roots, &std::sync::atomic::AtomicBool::new(false)) {
                            let _ = tx.send(Msg::MftDone(Ok(s)));
                            ctx.request_repaint();
                            return;
                        }
                    }
                    let r = crate::win::shell::run_self_elevated("--indice-mft").and_then(|code| {
                        let log = std::fs::read_to_string(crate::settings::index_dir().join("mft.log")).unwrap_or_default();
                        if code == 0 { Ok(log) } else { Err(if log.trim().is_empty() { format!("el ayudante terminó con {code}") } else { log.trim().replace('\n', " · ") }) }
                    });
                    let _ = tx.send(Msg::MftDone(r));
                    ctx.request_repaint();
                });
            }
            Action::ConnectServer => self.address_edit = Some(r"\\".into()),
            Action::ForgetServer(s) => {
                self.settings.servers.retain(|x| !x.eq_ignore_ascii_case(&s));
                self.settings.save();
            }
            Action::SendToPhone(paths) => {
                let paths = if paths.is_empty() { self.tab().selected_paths() } else { paths };
                let files: Vec<PathBuf> = paths.iter().filter(|p| p.is_file()).cloned().collect();
                if files.is_empty() {
                    self.notify("Elige uno o más archivos (las carpetas no se pueden enviar; comprímelas antes)", false);
                    return;
                }
                if self.phone.server.is_none() {
                    self.phone_start();
                }
                if let Some(rx) = &self.phone.server {
                    let mut sh = rx.shared.lock().unwrap();
                    for f in files {
                        if !sh.contains(&f) {
                            sh.push(f);
                        }
                    }
                }
                self.phone.open = true;
            }
            Action::DiskMap(p) => {
                if self.diskmap.as_ref().is_some_and(|d| d.tab == self.tab().id && d.root == p) {
                    self.diskmap = None;
                } else if crate::archive::is_inside(&p) || crate::archive::split(&p).is_some_and(|_| !p.is_dir()) {
                    self.notify("El mapa de uso no funciona dentro de un comprimido", false);
                } else {
                    self.open_disk_map(p);
                }
            }
            Action::NewTabAt(p) => {
                let i = self.add_tab(normalize(&p));
                self.active = i;
                self.load(i);
            }
            Action::OpenSelected => {
                let t = self.tab();
                let mut sel: Vec<u32> = t.selected.iter().copied().collect();
                sel.sort_by_key(|&i| t.row_of(i));
                let dirs: Vec<PathBuf> =
                    sel.iter().filter(|&&i| t.items[i as usize].entry.is_dir()).map(|&i| t.item_path(i)).collect();
                let files: Vec<PathBuf> =
                    sel.iter().filter(|&&i| !t.items[i as usize].entry.is_dir()).map(|&i| t.item_path(i)).collect();
                for f in files {
                    self.apply(Action::OpenPath(f));
                }
                let mut dirs = dirs.into_iter();
                if let Some(d) = dirs.next() {
                    for extra in dirs {
                        self.apply(Action::NewTabAt(extra));
                    }
                    self.navigate(d);
                }
            }
            Action::OpenPath(p) => {
                if crate::win::network::server_of(&p).is_some() || p.is_dir() || crate::archive::kind_of(&p).is_some() && p.is_file() {
                    // Los comprimidos se abren como carpetas (con «Abrir con» se abren fuera).
                    self.navigate(p);
                } else if let Some((archive, inner)) = crate::archive::split(&p) {
                    if crate::archive::open(&archive).is_ok_and(|l| l.is_dir(&inner)) {
                        self.navigate(p);
                        return;
                    }
                    // Un archivo de dentro: se extrae a un temporal y se abre desde ahí.
                    let tx = self.tx.clone();
                    self.notify(format!("Abriendo «{}»…", p.file_name().unwrap_or_default().to_string_lossy()), false);
                    spawn("abrir de comprimido", move || {
                        com_init();
                        let r = crate::archive::materialize(&p, u64::MAX).and_then(|real| shell::open(&real));
                        let _ = tx.send(archive_failed(&p, Action::OpenPath(p.clone()), r));
                    });
                } else {
                    let tx = self.tx.clone();
                    spawn("abrir", move || {
                        com_init();
                        let _ = tx.send(Msg::OpDone(shell::open(&p)));
                    });
                }
            }
            Action::OpenWith(p) => {
                let tx = self.tx.clone();
                spawn("abrir con", move || {
                    com_init();
                    let real = if crate::archive::is_inside(&p) { crate::archive::materialize(&p, u64::MAX) } else { Ok(p.clone()) };
                    let _ = tx.send(archive_failed(&p, Action::OpenWith(p.clone()), real.and_then(|p| shell::open_with(&p))));
                });
            }
            Action::OpenLocation(p) => {
                if let Some(parent) = p.parent() {
                    self.navigate(parent.to_path_buf());
                    if let Some(n) = p.file_name() {
                        self.tab_mut().reselect = vec![n.to_string_lossy().into_owned()];
                    }
                }
            }
            Action::Back => self.go_back(),
            Action::Forward => self.go_forward(),
            Action::Up => self.go_up(),
            Action::Refresh => {
                let t = self.tab_mut();
                t.reselect = t.selected.iter().map(|&i| t.items[i as usize].entry.name.to_string()).collect();
                self.load(self.active);
            }
            Action::NewTab => {
                let p = self.tab().path.clone();
                self.apply(Action::NewTabAt(p));
            }
            Action::CloseTab(i) if self.tabs.get(i).is_some_and(|t| t.pinned) => {
                self.notify("La pestaña está fijada: suéltala primero (clic derecho → No fijar)", false);
            }
            Action::PinTab(i) => {
                if i < self.tabs.len() {
                    let active_id = self.tabs[self.active].id;
                    let mut t = self.tabs.remove(i);
                    t.pinned = !t.pinned;
                    // Las fijadas van todas al principio; al soltarla, justo detrás de ellas.
                    let at = self.tabs.iter().take_while(|t| t.pinned).count();
                    self.tabs.insert(at, t);
                    self.active = self.tabs.iter().position(|t| t.id == active_id).unwrap_or(0);
                    self.save_session();
                }
            }
            Action::RenameTab(i) => {
                if let Some(t) = self.tabs.get(i) {
                    self.tab_rename = Some((t.id, t.label.clone().unwrap_or_else(|| t.title())));
                }
            }
            Action::MoveTab(from, to) => {
                if from < self.tabs.len() && to < self.tabs.len() && from != to {
                    let active_id = self.tabs[self.active].id;
                    let t = self.tabs.remove(from);
                    // Fijadas y sin fijar no se mezclan.
                    let pinned = self.tabs.iter().take_while(|t| t.pinned).count();
                    let to = if t.pinned { to.min(pinned) } else { to.max(pinned) };
                    self.tabs.insert(to.min(self.tabs.len()), t);
                    self.active = self.tabs.iter().position(|t| t.id == active_id).unwrap_or(0);
                    self.save_session();
                }
            }
            Action::CloseTab(i) => {
                if self.tabs.len() > 1 && i < self.tabs.len() {
                    self.tabs[i].cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.tabs.remove(i);
                    if self.active >= self.tabs.len() || self.active > i {
                        self.active = self.active.saturating_sub(1).min(self.tabs.len() - 1);
                    }
                }
            }
            Action::SelectTab(i) => {
                if i < self.tabs.len() {
                    self.active = i;
                    self.address_edit = None;
                    self.rename = None;
                }
            }
            Action::Copy | Action::Cut => {
                let cut = matches!(a, Action::Cut);
                let paths = self.tab().selected_paths();
                if paths.is_empty() {
                    return;
                }
                if paths.iter().any(|p| crate::archive::is_inside(p)) {
                    // Copiar desde un comprimido: se extrae a un temporal y se copia eso, como hace
                    // el Explorador de Windows. Cortar no tiene sentido (es de solo lectura).
                    let tx = self.tx.clone();
                    self.notify(format!("Preparando {} elemento(s)…", paths.len()), false);
                    spawn("copiar de comprimido", move || {
                        let dest = crate::archive::temp_root().join(format!("copia-{}", stamp()));
                        let r = crate::archive::extract_items(&paths, &dest, &Default::default()).and_then(|out| {
                            clipboard::set_files(&out, false)?;
                            Ok(out.len())
                        });
                        let _ = tx.send(match r {
                            Ok(n) => Msg::Info(format!("{n} elemento(s) copiado(s): pégalos donde quieras")),
                            Err(e) => archive_failed(&paths[0], Action::Copy, Err(format!("No se pudo copiar: {e}"))),
                        });
                    });
                    return;
                }
                match clipboard::set_files(&paths, cut) {
                    Ok(()) => {
                        self.cut = if cut { paths.iter().cloned().collect() } else { HashSet::new() };
                        let n = paths.len();
                        let verb = if cut { "cortado" } else { "copiado" };
                        self.notify(format!("{n} elemento(s) {verb}(s)"), false);
                    }
                    Err(e) => self.notify(e, true),
                }
            }
            Action::Paste(target) => {
                let Some((files, cut)) = clipboard::get_files() else {
                    self.notify("El portapapeles no tiene archivos", false);
                    return;
                };
                if cut {
                    self.cut.clear();
                }
                if self.add_to_archive(files.clone(), &target) {
                    return;
                }
                let kind = if cut { crate::ops::Kind::Move } else { crate::ops::Kind::Copy };
                self.ops.push(kind, files, target);
                self.ops_open = true;
            }
            Action::CopyPath => {
                let paths = self.tab().selected_paths();
                let text = if paths.is_empty() {
                    self.tab().path.display().to_string()
                } else {
                    paths.iter().map(|p| format!("\"{}\"", p.display())).collect::<Vec<_>>().join("\r\n")
                };
                self.ctx.copy_text(text);
                self.notify("Ruta copiada", false);
            }
            Action::StartRename => {
                let t = self.tab();
                if t.selected.len() > 1 {
                    let paths = t.selected_paths();
                    self.bulk = Some(bulk::BulkRename { paths, opts: bulk::BulkOpts { start: 1, ..Default::default() }, first: true });
                    return;
                }
                if let Some(i) = t.cursor.filter(|c| t.selected.contains(c)).or_else(|| t.selected.iter().next().copied()) {
                    self.rename = Some(Rename { tab: t.id, item: i, text: t.items[i as usize].entry.name.to_string(), first: true });
                }
            }
            Action::Recycle => {
                let paths = self.tab().selected_paths();
                if paths.is_empty() {
                    return;
                }
                // Dentro de un comprimido no hay Papelera: se pregunta y se quita para siempre.
                if paths.iter().any(|p| crate::archive::is_inside(p)) {
                    self.confirm_delete = Some(paths);
                    return;
                }
                let tx = self.tx.clone();
                let n = paths.len();
                spawn("papelera", move || {
                    com_init();
                    match shell::recycle_tracked(&paths) {
                        Ok(done) => {
                            let _ = tx.send(Msg::Info(format!("{n} elemento(s) enviados a la Papelera")));
                            if !done.is_empty() {
                                let _ = tx.send(Msg::Undoable(UndoOp::Trashed(done)));
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Msg::OpDone(Err(e)));
                        }
                    }
                });
            }
            Action::AskDelete => {
                let paths = self.tab().selected_paths();
                if !paths.is_empty() {
                    self.confirm_delete = Some(paths);
                }
            }
            Action::NewFolder => {
                if self.archive_new_folder() {
                    return;
                }
                self.create_new(true);
            }
            Action::NewTextFile => {
                if crate::archive::is_inside(&self.tab().path) {
                    self.notify("No se puede crear un documento dentro de un comprimido", true);
                    return;
                }
                self.create_new(false);
            }
            Action::ShellVerb(verb) => {
                let mut paths = self.tab().selected_paths();
                let parent = paths.first().and_then(|p| p.parent()).map(Path::to_path_buf);
                paths.retain(|p| p.parent().map(Path::to_path_buf) == parent);
                if paths.is_empty() {
                    return;
                }
                let tx = self.tx.clone();
                crate::win::shellmenu::invoke_verb(paths, verb, move |r| {
                    if let Err(e) = r {
                        let _ = tx.send(Msg::OpDone(Err(e)));
                    }
                });
            }
            Action::InvertSelection => {
                let t = self.tab_mut();
                let sel: std::collections::HashSet<u32> = t.view.iter().copied().filter(|i| !t.selected.contains(i)).collect();
                t.selected = sel;
            }
            Action::SelectNone => self.tab_mut().selected.clear(),
            Action::Properties(p) => shell::properties(&p),
            Action::Terminal(p) => shell::open_terminal(&p),
            Action::Reveal(p) => shell::reveal_in_explorer(&p),
            Action::Pin(p) => {
                if !self.settings.favorites.contains(&p) {
                    self.settings.favorites.push(p);
                    self.settings.save();
                }
            }
            Action::Unpin(p) => {
                self.settings.favorites.retain(|f| f != &p);
                self.settings.save();
            }
            Action::SetView(v) => {
                self.tab_mut().view_mode = v;
                self.settings.view = v;
                let t = self.tab_mut();
                t.scroll_to = t.cursor.and_then(|c| t.row_of(c));
                self.settings.save();
            }
            Action::SetTheme(th) => {
                self.settings.theme = th;
                self.apply_look();
                crate::win::material::configure(self.settings.material_icons, !self.settings.is_dark());
                self.settings.save();
            }
            Action::ToggleTag(tag) => {
                let paths = self.tab().selected_paths();
                if !paths.is_empty() {
                    self.tags.toggle(&paths, tag);
                    if self.tab().tag() == Some(tag) {
                        self.apply(Action::Refresh);
                    }
                }
            }
            Action::ClearTags => {
                let paths = self.tab().selected_paths();
                self.tags.clear(&paths);
                if self.tab().tag().is_some() {
                    self.apply(Action::Refresh);
                }
            }
            Action::ShowTag(tag) => {
                let t = self.tab_mut();
                if !t.is_search() {
                    t.folder_sort = t.sort;
                    t.sort = (SortCol::Name, true);
                }
                t.mode = Mode::Tag(tag);
                t.filter.clear();
                t.reselect.clear();
                self.search_due = None;
                self.load(self.active);
            }
            Action::Undo | Action::Redo => {
                let redo = matches!(a, Action::Redo);
                if self.undo_busy {
                    return;
                }
                let Some(op) = (if redo { self.redo.pop() } else { self.undo.pop() }) else {
                    self.notify(if redo { "Nada que rehacer" } else { "Nada que deshacer" }, false);
                    return;
                };
                self.undo_busy = true;
                let tx = self.tx.clone();
                spawn("deshacer", move || {
                    let r = op.run(redo);
                    let _ = tx.send(Msg::UndoDone(op, redo, r));
                });
            }
            Action::ShellMenu(paths) => {
                let mut paths = if paths.is_empty() { self.tab().selected_paths() } else { paths };
                if paths.is_empty() {
                    paths.push(self.tab().path.clone());
                }
                // El menú de Windows es de una sola carpeta: en una búsqueda, la del primero.
                let parent = paths[0].parent().map(Path::to_path_buf);
                paths.retain(|p| p.parent().map(Path::to_path_buf) == parent);
                let tx = self.tx.clone();
                crate::win::shellmenu::context_menu(paths, move |r| {
                    if let Err(e) = r {
                        let _ = tx.send(Msg::OpDone(Err(e)));
                    }
                });
            }
            Action::DragOut(i) => {
                let t = self.tab_mut();
                if !t.selected.contains(&i) {
                    t.click(i, false, false);
                }
                let mut paths = t.selected_paths();
                if !paths.iter().any(|p| crate::archive::is_inside(p)) {
                    // Dentro de la ventana se lleva Lince; si sale, pasa a ser de Windows.
                    self.start_drag(paths);
                    return;
                }
                let parent = paths.first().and_then(|p| p.parent()).map(Path::to_path_buf);
                paths.retain(|p| p.parent().map(Path::to_path_buf) == parent);
                if paths.first().is_some_and(|p| crate::archive::is_inside(p)) {
                    // Arrastrar desde un comprimido: se extrae antes (si no es enorme) y se arrastra eso.
                    let size: u64 = paths
                        .iter()
                        .filter_map(|p| {
                            let (a, inner) = crate::archive::split(p)?;
                            let l = crate::archive::open(&a).ok()?;
                            Some(l.get(&inner).map_or(0, |n| n.size) + l.subtree(&inner).iter().map(|n| n.size).sum::<u64>())
                        })
                        .sum();
                    if size > 256 << 20 {
                        self.notify("Es mucho para arrastrar desde el comprimido: usa «Extraer» o Copiar", false);
                        return;
                    }
                    let dest = crate::archive::temp_root().join(format!("arrastre-{}", stamp()));
                    match crate::archive::extract_items(&paths, &dest, &Default::default()) {
                        Ok(out) => {
                            crate::win::shellmenu::drag_out(&out);
                            self.drag_echo = Some((out, Instant::now()));
                        }
                        Err(e) => self.notify(format!("No se pudo extraer: {e}"), true),
                    }
                    return;
                }
                if !paths.is_empty() {
                    // Bloquea hasta soltar (el bucle de arrastre de OLE sigue pintando la ventana).
                    crate::win::shellmenu::drag_out(&paths);
                    self.drag_echo = Some((paths, Instant::now()));
                }
            }
            Action::SlowClick(i) => self.slow_click(i),
            Action::ShelfAdd(p) => self.shelf_add(p),
            Action::ShelfToggle => {
                self.shelf.open = !self.shelf.open;
                self.shelf.prune();
            }
            Action::ShelfDrop(mv) => self.shelf_drop(mv),
            Action::ShelfClear => {
                self.shelf.items.clear();
                shelf::save(&self.shelf.items);
            }
            Action::Rules => self.open_rules(),
            Action::Versions(p) => {
                let p = if p.as_os_str().is_empty() { self.tab().selected_paths().into_iter().next().unwrap_or_default() } else { p };
                self.open_versions(p);
            }
            Action::NewVault => self.new_vault_dialog(),
            Action::Organize => self.open_organize(),
            Action::ImageTool(k) => self.open_image_tool(k),
            Action::ImageMeta(p) => self.open_image_meta(p),
            Action::CompareImages => self.compare_images(),
            Action::ExtractHere(a) => self.extract_here(a),
            Action::VerifyArchive(a) => self.verify_archive(a),
            Action::OpenEditor(p) => self.open_editor(p),
            Action::GitWindow(p, tab) => self.open_git(p, tab),
            Action::CustomizeFolder(p) => self.open_identity(p),
            Action::LockVault(p) => {
                let v = if p.as_os_str().is_empty() { self.current_vault() } else { Some(p) };
                if let Some(v) = v {
                    self.lock_vault(&v, false);
                }
            }
            Action::FolderSizes => {
                if let Some(c) = self.sizing.take() {
                    c.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                let t = self.tab();
                let dirs: Vec<PathBuf> = t.view.iter().filter(|&&k| t.items[k as usize].entry.is_dir()).map(|&k| t.item_path(k)).collect();
                if dirs.is_empty() {
                    self.notify("No hay carpetas en la vista", false);
                    return;
                }
                let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
                self.sizing = Some(cancel.clone());
                self.notify(format!("Calculando el tamaño de {} carpeta(s)…", dirs.len()), false);
                let tx = self.tx.clone();
                let ctx = self.ctx.clone();
                spawn("tamaños", move || {
                    shell::below_normal_thread();
                    let n = dirs.len();
                    dirs.par_iter().for_each(|d| {
                        let size = listing::dir_size(d, &cancel);
                        if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
                            let _ = tx.send(Msg::DirSize(d.clone(), size));
                            ctx.request_repaint();
                        }
                    });
                    if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
                        let _ = tx.send(Msg::DirSizesDone(n));
                        ctx.request_repaint();
                    }
                });
            }
            Action::ToggleSidebar => {
                self.settings.sidebar = !self.settings.sidebar;
                self.settings.save();
            }
            Action::TogglePreview => {
                self.settings.preview = !self.settings.preview;
                self.settings.save();
            }
            Action::ToggleHidden => {
                self.settings.show_hidden = !self.settings.show_hidden;
                self.settings.save();
                self.apply(Action::Refresh);
            }
            Action::GoTo => {
                self.address_edit = Some(self.tab().path.display().to_string());
                self.focus_address = true;
            }
            Action::FocusSearch => self.focus_search = true,
            Action::TerminalHere => shell::open_terminal(&self.tab().path),
            Action::CloseActiveTab => self.apply(Action::CloseTab(self.active)),
            Action::Palette(q) => self.open_palette(&q),
            Action::ToggleSplit => self.toggle_split(),
            Action::NavigateSelect(dir, name) => {
                if normalize(&dir) != self.tab().path {
                    self.navigate(dir);
                    self.tab_mut().reselect = vec![name];
                } else {
                    let t = self.tab_mut();
                    if let Some(i) = t.view.iter().copied().find(|&k| t.items[k as usize].entry.name.eq_ignore_ascii_case(&name)) {
                        t.click(i, false, false);
                        t.scroll_to = t.row_of(i);
                    }
                }
            }
            Action::ColumnRight => {
                let t = self.tab();
                let dir = (t.selected.len() == 1).then(|| *t.selected.iter().next().unwrap()).filter(|&i| t.items[i as usize].entry.is_dir()).map(|i| t.item_path(i));
                if let Some(d) = dir {
                    // Entra con el primer elemento seleccionado, como en el Finder.
                    let first = self.cols.first_of(&d);
                    self.navigate(d);
                    if let Some(f) = first {
                        self.tab_mut().reselect = vec![f];
                    }
                }
            }
            Action::ColumnLeft => {
                let here = self.tab().path.clone();
                if let (Some(parent), Some(name)) = (here.parent(), here.file_name()) {
                    let name = name.to_string_lossy().into_owned();
                    self.navigate(parent.to_path_buf());
                    self.tab_mut().reselect = vec![name];
                }
            }
            Action::Extract(zip) => {
                let tx = self.tx.clone();
                self.notify(format!("Extrayendo «{}»…", zip.file_name().unwrap_or_default().to_string_lossy()), false);
                spawn("extraer", move || match crate::archive::extract(&zip, &Default::default()) {
                    Ok(dest) => {
                        let _ = tx.send(Msg::Info(format!("Extraído en «{}»", dest.file_name().unwrap_or_default().to_string_lossy())));
                        let _ = tx.send(Msg::Undoable(UndoOp::Extracted { zip, dest }));
                    }
                    Err(e) => {
                        let _ = tx.send(archive_failed(&zip, Action::Extract(zip.clone()), Err(format!("No se pudo extraer: {e}"))));
                    }
                });
            }
            Action::ExtractItems(items) => {
                let Some((archive, _)) = items.first().and_then(|p| crate::archive::split(p)) else { return };
                let Some(dest) = archive.parent().map(Path::to_path_buf) else { return };
                let tx = self.tx.clone();
                self.notify(format!("Extrayendo {} elemento(s)…", items.len()), false);
                let first = items[0].clone();
                spawn("extraer elementos", move || match crate::archive::extract_items(&items.clone(), &dest, &Default::default()) {
                    Ok(out) => {
                        let names: Vec<String> = out.iter().filter_map(|p| p.file_name()).map(|n| format!("«{}»", n.to_string_lossy())).take(3).collect();
                        let _ = tx.send(Msg::Info(format!("Extraído junto al comprimido: {}", names.join(", "))));
                        let _ = tx.send(Msg::Undoable(UndoOp::ExtractedItems { items, dest: out }));
                    }
                    Err(e) => {
                        let _ = tx.send(archive_failed(&first, Action::ExtractItems(vec![first.clone()]), Err(format!("No se pudo extraer: {e}"))));
                    }
                });
            }
            Action::Compress => {
                let sources = self.tab().selected_paths();
                // Todo en la misma carpeta (en una búsqueda puede haber de varias).
                let parent = sources.first().and_then(|p| p.parent()).map(Path::to_path_buf);
                let sources: Vec<PathBuf> = sources.into_iter().filter(|p| p.parent().map(Path::to_path_buf) == parent).collect();
                let Some(zip) = crate::archive::zip_name_for(&sources) else {
                    self.notify("Selecciona lo que quieras comprimir", false);
                    return;
                };
                let tx = self.tx.clone();
                self.notify(format!("Comprimiendo {} elemento(s)…", sources.len()), false);
                spawn("comprimir", move || match crate::archive::compress(&sources, &zip, &Default::default()) {
                    Ok(()) => {
                        let _ = tx.send(Msg::Info(format!("Creado «{}»", zip.file_name().unwrap_or_default().to_string_lossy())));
                        let _ = tx.send(Msg::Undoable(UndoOp::Compressed { sources, zip, pack: Default::default() }));
                    }
                    Err(e) => {
                        let _ = tx.send(Msg::OpDone(Err(format!("No se pudo comprimir: {e}"))));
                    }
                });
            }
            Action::SwitchPane => {
                if let Some(pair) = self.split {
                    let other = pair[1 - self.split_focus];
                    if let Some(i) = self.tabs.iter().position(|t| t.id == other) {
                        self.split_focus = 1 - self.split_focus;
                        self.active = i;
                        self.rename = None;
                    }
                }
            }
            Action::RunSearch => self.run_search(),
            Action::AdvancedSearch => {
                self.adv_search = !self.adv_search;
                if self.adv_search {
                    self.focus_search = true;
                }
            }
            Action::SetFilter(key, value) => {
                let t = self.tab_mut();
                t.filter = crate::core::query::set_filter(&t.filter, key, &value);
                self.adv_search = true;
                // El contenido hay que leerlo de verdad: "Solo esta carpeta" pasa a buscar en ella.
                if key == "contiene" && !value.is_empty() && self.settings.scope == Scope::ThisFolder {
                    self.settings.scope = Scope::Subfolders;
                }
                self.search_now();
            }
            Action::SaveSearch => {
                let t = self.tab();
                let query = t.filter.trim().to_string();
                if !query.is_empty() {
                    let place = t.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| t.path.display().to_string());
                    let name = match self.settings.scope {
                        Scope::Everywhere => query.clone(),
                        _ => format!("{query} · {place}"),
                    };
                    let s = crate::settings::SavedSearch { name: name.clone(), query, scope: self.settings.scope, path: t.path.clone() };
                    if !self.settings.searches.contains(&s) {
                        self.settings.searches.push(s);
                        self.settings.save();
                    }
                    self.notify(format!("Búsqueda guardada: {name}"), false);
                }
            }
            Action::OpenSearch(i) => {
                if let Some(s) = self.settings.searches.get(i).cloned() {
                    self.navigate(s.path.clone());
                    self.settings.scope = s.scope;
                    self.tab_mut().filter = s.query.clone();
                    self.adv_search = crate::core::query::Query::parse(&s.query).is_some_and(|q| q.is_advanced() || q.name.wants_dir().is_some());
                    self.search_now();
                }
            }
            Action::DeleteSearch(i) => {
                if i < self.settings.searches.len() {
                    self.settings.searches.remove(i);
                    self.settings.save();
                }
            }
            Action::ClearSearch => self.clear_search(),
            Action::SetScope(s) => {
                self.settings.scope = s;
                if s == Scope::ThisFolder && self.tab().is_search() {
                    let f = self.tab().filter.clone();
                    self.clear_search();
                    self.tab_mut().filter = f;
                    self.tab_mut().apply_filter();
                } else if self.tab().is_search() && !self.tab().filter.trim().is_empty() {
                    self.run_search();
                } else {
                    self.filter_changed();
                }
                self.settings.save();
            }
        }
    }

    /// Deja seleccionado lo que resultó de una operación en las pestañas que lo muestran.
    /// Lo que no se puede hacer dentro de un comprimido (es de solo lectura).
    fn blocked_in_archive(&self, a: &Action) -> bool {
        let here = || self.tab().in_archive;
        // En ZIP, 7z y tar se puede añadir, crear carpetas, cambiar nombres y borrar.
        let editable_here = || !self.tab().is_search() && here() && archedit::editable_target(&self.tab().path).is_some();
        match a {
            Action::StartRename | Action::NewFolder if editable_here() => false,
            Action::Recycle | Action::AskDelete if editable_here() => false,
            Action::Paste(p) if archedit::editable_target(p).is_some() => false,
            Action::Cut | Action::StartRename | Action::Recycle | Action::AskDelete | Action::NewFolder | Action::Compress | Action::CompressDialog | Action::FolderSizes => {
                !self.tab().is_search() && here() || self.tab().selected_paths().iter().any(|p| crate::archive::is_inside(p))
            }
            Action::TerminalHere => here(),
            Action::Paste(p) | Action::Properties(p) | Action::Terminal(p) | Action::Reveal(p) => crate::archive::is_inside(p) || crate::archive::split(p).is_some_and(|_| !p.exists()),
            Action::ShellMenu(paths) => {
                if paths.is_empty() { here() || self.tab().selected_paths().iter().any(|p| crate::archive::is_inside(p)) } else { paths.iter().any(|p| crate::archive::is_inside(p)) }
            }
            _ => false,
        }
    }

    fn select_after(&mut self, paths: &[PathBuf]) {
        for t in self.tabs.iter_mut().filter(|t| !t.is_search()) {
            let names: Vec<String> = paths.iter().filter(|p| p.parent() == Some(t.path.as_path())).filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).collect();
            if !names.is_empty() {
                t.reselect = names;
                t.reload_at = Some(Instant::now() + Duration::from_millis(200));
            }
        }
    }

    /// El título de una pestaña, con el nombre de la etiqueta si muestra una.
    pub fn title_of(&self, t: &Tab) -> String {
        if let Some(l) = &t.label {
            return l.clone();
        }
        match t.mode {
            Mode::Tag(k) => self.settings.tags.get(k as usize).map_or("Etiqueta".into(), |d| d.name.clone()),
            _ => t.title(),
        }
    }

    /// Anota una operación para Ctrl+Z (lo rehecho deja de valer).
    pub fn record(&mut self, op: UndoOp) {
        self.undo.push(op);
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn commit_rename(&mut self) {
        let Some(r) = self.rename.take() else { return };
        let Some(t) = self.tabs.iter_mut().find(|t| t.id == r.tab) else { return };
        if r.item as usize >= t.items.len() {
            return;
        }
        let old = t.item_path(r.item);
        let new_name = r.text.trim().trim_end_matches('.').to_string();
        if new_name.is_empty() || new_name == *t.items[r.item as usize].entry.name {
            return;
        }
        if new_name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
            self.notify("Un nombre no puede contener \\ / : * ? \" < > |", true);
            return;
        }
        if crate::archive::is_inside(&old) && self.archive_rename(&old, &new_name) {
            return;
        }
        let new = old.with_file_name(&new_name);
        match std::fs::rename(crate::win::wide::long_path(&old), crate::win::wide::long_path(&new)) {
            Ok(()) => {
                self.tags.renamed(&old, &new);
                crate::identity::renamed(&old, &new);
                self.undo.push(UndoOp::Renamed(vec![(old.clone(), new.clone())]));
                self.redo.clear();
                let Some(t) = self.tabs.iter_mut().find(|t| t.id == r.tab) else { return };
                t.items[r.item as usize].entry.name = new_name.clone().into();
                t.resort();
                t.scroll_to = t.row_of(r.item);
                t.reselect = vec![new_name];
            }
            Err(e) => self.notify(format!("No se pudo cambiar el nombre: {e}"), true),
        }
    }

    pub fn delete_permanently(&mut self, paths: Vec<PathBuf>) {
        if paths.iter().any(|p| crate::archive::is_inside(p)) {
            self.archive_delete(&paths);
            return;
        }
        let tx = self.tx.clone();
        spawn("eliminar", move || {
            let _ = tx.send(Msg::OpDone(shell::file_op(shell::FileOp::Delete, &paths, None).map(|_| ())));
        });
    }

    /// Archivos soltados sobre la ventana: se copian a la carpeta actual.
    pub fn dropped(&mut self, files: Vec<PathBuf>) {
        if self.drop_on_shelf(&files) {
            self.drag_echo = None;
            return;
        }
        if let Some(target) = self.folder_under_cursor().or_else(|| self.drop_target()) {
            self.drag_echo = None;
            self.drop_into(files, target);
            return;
        }
        // Lo que se acaba de arrastrar desde aquí mismo y se soltó en la ventana: nada que hacer.
        if let Some((sent, at)) = &self.drag_echo
            && at.elapsed() < Duration::from_secs(3)
            && files.iter().all(|f| sent.contains(f))
        {
            self.drag_echo = None;
            return;
        }
        let target = self.tab().path.clone();
        if files.is_empty() || self.tab().is_search() {
            return;
        }
        if self.add_to_archive(files.clone(), &target) {
            return;
        }
        self.ops.push(crate::ops::Kind::Copy, files, target);
        self.ops_open = true;
    }

    /// Lo escrito en la barra de direcciones: una carpeta, un archivo o un comando.
    pub fn address_go(&mut self, text: String) {
        let raw = text.trim().trim_matches('"');
        if raw.is_empty() {
            return;
        }
        if let Some(place) = places::parse(raw) {
            self.navigate(place);
            self.address_edit = None;
            return;
        }
        let expanded = expand_env(raw);
        let mut p = PathBuf::from(&expanded);
        if p.is_relative() {
            p = self.tab().path.join(&p);
        }
        if p.is_dir() || crate::archive::split(&p).is_some() {
            self.apply(Action::OpenPath(p));
            self.address_edit = None;
        } else if p.is_file() {
            self.apply(Action::OpenPath(p));
            self.address_edit = None;
        } else {
            // Como en el Explorador: "cmd", "code .", "notepad" se ejecutan en la carpeta actual.
            let cwd = self.tab().path.clone();
            match shell::run_command(raw, &cwd) {
                Ok(()) => self.address_edit = None,
                Err(_) => self.notify(format!("No se encuentra \"{raw}\""), true),
            }
        }
    }

    pub fn typeahead(&mut self, text: &str) {
        if self.typeahead.1.elapsed() > Duration::from_millis(900) {
            self.typeahead.0.clear();
        }
        self.typeahead.0.push_str(text);
        self.typeahead.1 = Instant::now();
        let p = self.typeahead.0.clone();
        self.tab_mut().jump_to_prefix(&p);
    }

    /// «Nueva carpeta» o «Nuevo documento de texto» en la carpeta actual, listo para renombrar.
    fn create_new(&mut self, folder: bool) {
        let dir = self.tab().path.clone();
        let base = if folder { "Nueva carpeta" } else { "Nuevo documento de texto.txt" };
        let mut name = base.to_string();
        let mut n = 2;
        while dir.join(&name).exists() {
            name = if folder { format!("{base} ({n})") } else { format!("Nuevo documento de texto ({n}).txt") };
            n += 1;
        }
        let made = if folder { std::fs::create_dir(dir.join(&name)) } else { std::fs::File::create_new(dir.join(&name)).map(|_| ()) };
        match made {
            Ok(()) => {
                let t = self.tab_mut();
                if t.is_search() {
                    return;
                }
                // Se añade a la vista ya, para poder renombrarla sin esperar al vigilante.
                let entry = listing::stat(&dir.join(&name)).unwrap_or(Entry {
                    name: name.clone().into(),
                    size: 0,
                    modified: 0,
                    attrs: if folder { crate::core::entry::ATTR_DIRECTORY } else { 0 },
                });
                t.items.push(Item { entry, parent: None });
                let idx = (t.items.len() - 1) as u32;
                t.resort();
                t.click(idx, false, false);
                t.scroll_to = t.row_of(idx);
                t.reload_at = None;
                let id = t.id;
                self.rename = Some(Rename { tab: id, item: idx, text: name.clone(), first: true });
                self.record(UndoOp::Created(dir.join(&name)));
            }
            Err(e) => self.notify(format!("No se pudo crear: {e}"), true),
        }
    }

    /// Carpetas visitadas hace poco (para la paleta de comandos).
    pub fn remember_recent(&mut self, p: &Path) {
        let p = p.to_path_buf();
        self.settings.recent.retain(|x| x != &p);
        self.settings.recent.insert(0, p);
        self.settings.recent.truncate(40);
    }

    pub fn save_session(&mut self) {
        self.settings.tabs = self.tabs.iter().map(|t| t.path.clone()).collect();
        self.settings.tab_info = self.tabs.iter().map(|t| crate::settings::TabInfo { pinned: t.pinned, label: t.label.clone() }).collect();
        self.settings.active_tab = self.active;
        self.settings.sort = self.tabs[self.active].folder_sort;
        self.settings.save();
        self.save_icon_cache();
    }

    pub fn set_index(&mut self, on: bool) {
        self.settings.index_drives = on;
        if on && self.index.is_none() {
            self.index = Some(Arc::new(start_index()));
        } else if !on && let Some(s) = self.index.take() {
            s.stop();
        }
        self.settings.save();
    }
}

impl crate::gfx::App for ExplorerApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        // El atlas de letras de egui mide tanto de ancho como la textura más grande que admita la
        // tarjeta (16.384 px en NVIDIA): ~100 MB en memoria para unos pocos glifos. Con 4.096 crece
        // solo lo que hace falta. Las miniaturas y vistas previas no pasan de 1.600 px.
        raw.max_texture_side = Some(raw.max_texture_side.unwrap_or(4096).min(4096));
        self.intercept_close(raw);
    }

    fn logic(&mut self, ctx: &egui::Context) {
        let _ = ctx;
        // Escondida no hay `ui`: los mensajes (abrir una carpeta, el listado) se atienden aquí.
        if self.bg.hidden.is_some() {
            self.pump();
        }
        self.background_logic();
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let first = self.frames < 3;
        if first {
            crate::trace::mark(&format!("fotograma {}: empieza", self.frames));
        }
        self.pump();
        self.phone_poll();
        self.ops_poll();
        // Iconos Material: si cambió el ajuste o el tema, se vuelven a pedir los de extensión.
        if crate::win::material::configure(self.settings.material_icons, !self.pal.dark) {
            self.icon_cache.retain(|(k, s), _| !(matches!(k, IconKey::Ext(_)) && *s == IconSize::Small || matches!(k, IconKey::Badge(_))));
        }
        self.demo_tick();
        self.draw(ui);
        ui::hand_cursor(ui.ctx());
        if first {
            crate::trace::mark(&format!("fotograma {}: dibujado", self.frames));
        }
        self.frames += 1;
        // Mientras algo está en marcha la vista se refresca; si no, solo cuando algo cambia.
        let busy = self.tabs.iter().any(|t| t.loading)
            || self.index.as_ref().is_some_and(|s| s.slots.iter().any(|x| x.rebuilding.load(std::sync::atomic::Ordering::Relaxed)));
        let ctx = self.ctx.clone();
        // Indexar en segundo plano no cuenta: no pinta nada nuevo.
        let working = self.tabs.iter().any(|t| t.loading) || self.ops.active() > 0;
        self.idle_trim(&ctx, working);
        if busy {
            self.ctx.request_repaint_after(Duration::from_millis(250));
        } else if self.status.is_some() || self.search_due.is_some() || self.tabs.iter().any(|t| t.reload_at.is_some()) {
            self.ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn on_exit(&mut self) {
        self.save_session();
        if let Some(s) = &self.index {
            s.stop();
        }
        // Que ningún hilo (listados de red, miniaturas, el servidor del teléfono) deje el proceso
        // vivo y sin ventana: todo está guardado.
        std::process::exit(0);
    }
}

/// Busca en la caché; si no está, lo pide al hilo de iconos y de momento devuelve `None`.
pub(crate) fn icon_lookup(
    cache: &mut HashMap<(IconKey, IconSize), Option<egui::TextureHandle>>,
    worker: &IconWorker,
    key: IconKey,
    size: IconSize,
    sample: Option<PathBuf>,
) -> Option<egui::TextureId> {
    let k = (key, size);
    match cache.get(&k) {
        Some(Some(t)) => Some(t.id()),
        Some(None) => None,
        None => {
            worker.request(IconReq { key: k.0.clone(), size, sample });
            cache.insert(k, None);
            None
        }
    }
}

/// Sigue en segundo plano a las carpetas personalizadas que cambiaron de sitio (ver
/// [`crate::identity::reconcile`]). Como mucho una vez cada 2 s.
pub(crate) fn reconcile_identity(ctx: egui::Context) {
    static LAST: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
    {
        let mut g = LAST.lock().unwrap();
        if g.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(2)) {
            return;
        }
        *g = Some(Instant::now());
    }
    spawn("identidad", move || {
        if crate::identity::reconcile() {
            ctx.request_repaint();
        }
    });
}

fn start_index() -> Service {
    let roots: Vec<PathBuf> = crate::win::drives::list()
        .into_iter()
        .filter(|d| d.kind == crate::win::drives::DriveKind::Fixed && d.total > 0)
        .map(|d| d.root)
        .collect();
    Service::start(roots, crate::settings::index_dir())
}

/// Un número que no se repite en esta sesión (nombres de carpetas temporales).
fn stamp() -> String {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    format!("{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

/// El mensaje de una operación con un comprimido: si falló por la contraseña, pedirla y repetir
/// `retry`; si no, el resultado tal cual.
fn archive_failed(path: &Path, retry: Action, r: Result<(), String>) -> Msg {
    match r {
        Err(e) if crate::archive::needs_password(&e) => match crate::archive::split(path) {
            Some((archive, _)) => Msg::NeedPassword(archive, retry, e.contains(crate::archive::WRONG_PASSWORD)),
            None => Msg::OpDone(Err(e)),
        },
        r => Msg::OpDone(r),
    }
}

fn spawn(name: &str, f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name(name.into()).spawn(f);
}

fn com_init() {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED | windows::Win32::System::Com::COINIT_DISABLE_OLE1DDE,
        );
    }
}

/// Vigila la carpeta de una pestaña: cualquier cambio pide recargarla.
fn watch_folder(path: &Path, tab: u64, tx: Sender<Msg>, ctx: egui::Context) -> Option<notify::RecommendedWatcher> {
    use notify::Watcher;
    let mut w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(ev) = res
            && !matches!(ev.kind, notify::EventKind::Access(_))
        {
            let _ = tx.send(Msg::FsChanged(tab));
            ctx.request_repaint();
        }
    })
    .ok()?;
    w.watch(path, notify::RecursiveMode::NonRecursive).ok()?;
    Some(w)
}

/// "C:" → "C:\", sin barras finales sobrantes.
pub fn normalize(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    let s = s.replace('/', "\\");
    if s.len() == 2 && s.ends_with(':') {
        return PathBuf::from(format!("{s}\\"));
    }
    let trimmed = s.trim_end_matches('\\');
    if trimmed.len() == 2 && trimmed.ends_with(':') {
        return PathBuf::from(format!("{trimmed}\\"));
    }
    PathBuf::from(trimmed)
}

fn child_name(parent: &Path, child: &Path) -> Option<String> {
    (child.parent() == Some(parent)).then(|| child.file_name().map(|n| n.to_string_lossy().into_owned()))?
}

/// Expande %VARIABLES% como hace el Explorador en la barra de direcciones.
pub(crate) fn expand_env(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('%') {
        out.push_str(&rest[..a]);
        let after = &rest[a + 1..];
        match after.find('%') {
            Some(b) => {
                let name = &after[..b];
                match std::env::var(name) {
                    Ok(v) => out.push_str(&v),
                    Err(_) => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[b + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

