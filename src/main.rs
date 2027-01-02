#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Explorador: explorador de archivos para Windows, rápido y que nunca espera al disco.

mod app;
mod archive;
mod core;
mod gfx;
mod lan;
mod ops;
mod rules;
mod identity;
mod imgtools;
mod search;
mod settings;
mod trace;
mod win;

use std::path::PathBuf;

use settings::{APP_NAME, Settings};

fn main() -> Result<(), String> {
    // Una carpeta pasada por línea de comandos se abre en una pestaña.
    // `explorador [carpeta] [--buscar texto] [--doble] [--paleta texto]`
    trace::mark("main");
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // El ayudante con permisos de administrador: crea los índices desde la MFT y termina.
    if args.iter().any(|a| a == "--indice-mft") {
        let dir = settings::index_dir();
        let log = search::service::build_from_mft(&dir);
        let _ = std::fs::write(dir.join("mft.log"), &log);
        std::process::exit(if log.contains(" entradas en ") { 0 } else { 1 });
    }
    // El índice rápido (ver `win::fastindex`). La copia elevada que lanza la tarea programada:
    if let Some(i) = args.iter().position(|a| a == "--indice-mft-tarea") {
        let Some(dir) = args.get(i + 1) else { std::process::exit(2) };
        std::process::exit(win::fastindex::task_main(std::path::Path::new(dir)));
    }
    // Activarlo (con permisos de administrador): pone el ayudante y crea ya los índices.
    if let Some(i) = args.iter().position(|a| a == "--activar-indice-rapido") {
        let Some(dir) = args.get(i + 1) else { std::process::exit(2) };
        let dir = std::path::Path::new(dir);
        let _ = std::fs::create_dir_all(dir);
        if let Err(e) = win::fastindex::install(dir) {
            let _ = std::fs::write(dir.join("mft.log"), format!("{e}\n"));
            std::process::exit(4);
        }
        std::process::exit(win::fastindex::task_main(dir));
    }
    if args.iter().any(|a| a == "--desactivar-indice-rapido") {
        std::process::exit(if win::fastindex::uninstall().is_ok() { 0 } else { 1 });
    }
    // El instalador: `--integrar menu,wine,predeterminado` activa la integración con Windows y
    // `--desintegrar` la quita (al desinstalar). Solo toca la del usuario y termina.
    if let Some(i) = args.iter().position(|a| a == "--integrar") {
        use win::registry::{CLASSES, set_context_menu, set_default, set_win_e};
        let list = args.get(i + 1).map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        let ok = list.split(',').all(|item| match item.trim() {
            "menu" => set_context_menu(true, CLASSES).is_ok(),
            "wine" => set_win_e(true, CLASSES).is_ok(),
            "predeterminado" => set_default(true, CLASSES).is_ok(),
            _ => true,
        });
        std::process::exit(if ok { 0 } else { 1 });
    }
    if args.iter().any(|a| a == "--desintegrar") {
        use win::registry::{CLASSES, set_context_menu, set_default, set_win_e};
        let _ = set_default(false, CLASSES);
        let _ = set_win_e(false, CLASSES);
        let _ = set_context_menu(false, CLASSES);
        // El ayudante del índice rápido vive fuera de la carpeta de Lince: quitarlo pide permiso.
        if win::fastindex::installed() {
            let _ = win::shell::run_self_elevated("--desactivar-indice-rapido");
        }
        std::process::exit(0);
    }
    // Una carpeta se abre; un archivo abre su carpeta con él seleccionado.
    // «Este equipo» y la Papelera llegan como `shell:MyComputerFolder` (Win+E) o `shell:RecycleBinFolder`.
    let start = args
        .first()
        .map(|a| app::places::parse(&a.to_string_lossy()).unwrap_or_else(|| PathBuf::from(a)))
        .filter(|p| p.exists() || archive::split(p).is_some() || win::network::server_of(p).is_some() || app::places::is_place(p));
    // Si ya hay uno abierto, se le pasa la carpeta y este termina (las opciones de prueba abren otro).
    let flags = args.iter().any(|a| a.to_string_lossy().starts_with("--"));
    if !flags && win::instance::send_to_running(start.as_deref()) {
        return Ok(());
    }
    // La tarjeta tarda en dar su dispositivo: que vaya empezando mientras se prepara lo demás.
    gfx::prepare();
    let query = args.iter().position(|a| a == "--buscar").and_then(|i| args.get(i + 1)).map(|q| q.to_string_lossy().into_owned());
    let palette = args.iter().position(|a| a == "--paleta").map(|i| args.get(i + 1).map(|q| q.to_string_lossy().into_owned()).unwrap_or_default());
    let split = args.iter().any(|a| a == "--doble");
    let disk_map = args.iter().any(|a| a == "--mapa");
    let dupes = args.iter().any(|a| a == "--duplicados");
    let sync = args.iter().any(|a| a == "--sincronizar");
    let phone = args.iter().any(|a| a == "--telefono");
    let gallery = args.iter().any(|a| a == "--galeria");
    // Abrir la vista rápida con lo seleccionado (para probarla sin teclado).
    let look = args.iter().any(|a| a == "--rapida");
    let compare = args.iter().position(|a| a == "--comparar").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    let prefs = args.iter().position(|a| a == "--ajustes").map(|i| args.get(i + 1).and_then(|n| n.to_str()?.parse().ok()).unwrap_or(0usize));
    let send = args.iter().position(|a| a == "--enviar").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    // Para probar la cola sin teclado: --copiar ORIGEN DESTINO.
    let copy = args.iter().position(|a| a == "--copiar").and_then(|i| Some((PathBuf::from(args.get(i + 1)?), PathBuf::from(args.get(i + 2)?))));
    settings::migrate_old_data();
    let settings = Settings::load();
    trace::mark("configuración leída");

    let viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_inner_size([1200.0, 760.0])
        .with_min_inner_size([640.0, 400.0])
        // Sin la barra de título de Windows: la dibujamos nosotros, al estilo de macOS.
        .with_decorations(false)
        // Para que el material de Windows 11 (Mica, Acrylic) se vea donde no se pinta.
        .with_transparent(true)
        .with_drag_and_drop(true);
    trace::mark("abriendo la ventana");
    // Ctrl+C/X/V llegan como teclas (`false`): fuera de un cuadro de texto copian archivos.
    gfx::run(
        viewport,
        false,
        move |cc| {
            let mut a = app::ExplorerApp::new(cc, settings, start, query);
            trace::mark("aplicación creada");
            if split {
                a.apply(app::Action::ToggleSplit);
            }
            if disk_map {
                a.apply(app::Action::DiskMapHere);
            }
            if let Some(p) = compare {
                a.compare_with(p);
            }
            if sync {
                a.apply(app::Action::SyncSides);
            }
            if look {
                a.quicklook = true;
                // `--rapida otro.txt`: también ese (con dos elegidos, la vista rápida los compara).
                if let Some(also) = args.iter().position(|a| a == "--rapida").and_then(|i| args.get(i + 1)).filter(|s| !s.to_string_lossy().starts_with("--")) {
                    a.select_also(&also.to_string_lossy());
                }
            }
            if gallery {
                a.apply(app::Action::SetView(settings::ViewMode::Gallery));
            }
            if let Some(tab) = prefs {
                a.apply(app::Action::Settings);
                a.prefs.tab = tab;
            }
            if dupes {
                a.apply(app::Action::FindDuplicatesHere);
            }
            if let Some((from, to)) = copy {
                a.ops.push(ops::Kind::Copy, vec![from], to);
            }
            if let Some(f) = send {
                a.apply(app::Action::SendToPhone(vec![f]));
            }
            if phone {
                a.apply(app::Action::PhoneReceive);
                a.phone_start();
            }
            if let Some(q) = palette {
                a.apply(app::Action::Palette(q));
            }
            Box::new(a)
        },
    )
}
