//! Atajos de teclado configurables. Cada orden tiene sus combinaciones por defecto; en
//! `config.json` (`shortcuts`) se guardan solo las que el usuario cambió, por su nombre
//! («goto»: ["Ctrl+L", "F4"]). Una lista vacía desactiva la orden.

use std::collections::HashMap;

use egui::{Event, InputState, Key, Modifiers};

/// Dónde vale un atajo: `Global` funciona aunque se esté escribiendo en un cuadro de texto
/// (si lleva Ctrl o Alt, o es una tecla de función); `List` solo con el foco en la lista.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    Global,
    List,
}

pub struct Command {
    pub id: &'static str,
    pub label: &'static str,
    pub scope: Scope,
    pub defaults: &'static [&'static str],
}

const fn c(id: &'static str, label: &'static str, scope: Scope, defaults: &'static [&'static str]) -> Command {
    Command { id, label, scope, defaults }
}

use Scope::{Global as G, List as L};

pub const COMMANDS: &[Command] = &[
    c("palette", "Paleta de comandos", G, &["Ctrl+P", "F1"]),
    c("palette_cmds", "Paleta (solo órdenes)", G, &["Ctrl+Shift+P"]),
    c("settings", "Configuración", G, &["Ctrl+Comma"]),
    c("quit", "Salir del todo", G, &["Ctrl+Q"]),
    c("connect", "Conectarse a un servidor", G, &["Ctrl+K"]),
    c("search", "Buscar", G, &["Ctrl+F", "F3", "Ctrl+E"]),
    c("adv_search", "Búsqueda avanzada", G, &["Ctrl+Shift+F"]),
    c("goto", "Ir a la carpeta", G, &["Ctrl+L", "Ctrl+Shift+G", "F4", "Alt+D"]),
    c("new_tab", "Nueva pestaña", G, &["Ctrl+T"]),
    c("close_tab", "Cerrar pestaña", G, &["Ctrl+W"]),
    c("next_tab", "Pestaña siguiente", G, &["Ctrl+Tab"]),
    c("prev_tab", "Pestaña anterior", G, &["Ctrl+Shift+Tab"]),
    c("new_folder", "Nueva carpeta", G, &["Ctrl+Shift+N"]),
    c("hidden", "Elementos ocultos", G, &["Ctrl+H"]),
    c("sidebar", "Barra lateral", G, &["Ctrl+B"]),
    c("preview", "Panel de vista previa", G, &["Alt+P"]),
    c("view_icons", "Ver como iconos", G, &["Ctrl+1"]),
    c("view_list", "Ver como lista", G, &["Ctrl+2"]),
    c("view_columns", "Ver como columnas", G, &["Ctrl+3"]),
    c("view_gallery", "Ver como galería", G, &["Ctrl+4"]),
    c("back", "Atrás", G, &["Alt+Left", "Ctrl+OpenBracket"]),
    c("forward", "Adelante", G, &["Alt+Right", "Ctrl+CloseBracket"]),
    c("up", "Subir a la carpeta superior", G, &["Alt+Up", "Ctrl+Up"]),
    c("refresh", "Actualizar", G, &["F5"]),
    c("compare", "Comparar los dos lados", G, &["Shift+F2"]),
    c("sync", "Sincronizar los dos lados", G, &["Ctrl+Shift+Y"]),
    c("copy_other", "Copiar al otro lado", G, &["Shift+F5"]),
    c("move_other", "Mover al otro lado", G, &["Shift+F6"]),
    c("disk_map", "Mapa de uso del disco", L, &["Ctrl+Shift+U"]),
    c("open", "Abrir", L, &["Enter", "Ctrl+Down"]),
    c("back_list", "Atrás (desde la lista)", L, &["Backspace"]),
    c("quicklook", "Vista rápida", L, &["Space"]),
    c("rename", "Cambiar el nombre", L, &["F2"]),
    c("copy", "Copiar", L, &["Ctrl+C"]),
    c("cut", "Cortar", L, &["Ctrl+X"]),
    c("paste", "Pegar", L, &["Ctrl+V"]),
    c("copy_path", "Copiar la ruta", L, &["Ctrl+Shift+C"]),
    c("recycle", "Mover a la Papelera", L, &["Delete", "Ctrl+Backspace"]),
    c("delete", "Eliminar definitivamente", L, &["Shift+Delete"]),
    c("undo", "Deshacer", L, &["Ctrl+Z"]),
    c("redo", "Rehacer", L, &["Ctrl+Y", "Ctrl+Shift+Z"]),
    c("select_all", "Seleccionar todo", L, &["Ctrl+A"]),
    c("split", "Vista doble", L, &["Ctrl+D"]),
    c("switch_pane", "Cambiar de panel", L, &["F6"]),
    c("sizes", "Tamaño de carpetas", L, &["Ctrl+Shift+S"]),
    c("shell_menu", "Menú de Windows", L, &["Shift+F10"]),
    c("shelf_add", "Añadir al estante", L, &["Ctrl+Shift+E"]),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Combo {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: Key,
}

impl Combo {
    pub fn parse(s: &str) -> Option<Combo> {
        let mut c = Combo { ctrl: false, shift: false, alt: false, key: Key::A };
        let parts: Vec<&str> = s.split('+').map(str::trim).collect();
        let (last, mods) = parts.split_last()?;
        for m in mods {
            match m.to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "cmd" => c.ctrl = true,
                "shift" | "mayús" | "mayus" => c.shift = true,
                "alt" => c.alt = true,
                _ => return None,
            }
        }
        // «Ctrl++» llega partido en dos vacíos.
        c.key = if last.is_empty() { Key::Plus } else { Key::from_name(last)? };
        Some(c)
    }

    /// Forma guardada en config.json (nombres de egui, en inglés).
    pub fn store(&self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s.push_str("Ctrl+");
        }
        if self.shift {
            s.push_str("Shift+");
        }
        if self.alt {
            s.push_str("Alt+");
        }
        s.push_str(self.key.name());
        s
    }

    /// Como se enseña: «Ctrl+Mayús+N», «Alt+←», «Supr».
    pub fn display(&self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s.push_str("Ctrl+");
        }
        if self.shift {
            s.push_str("Mayús+");
        }
        if self.alt {
            s.push_str("Alt+");
        }
        s.push_str(match self.key {
            Key::Space => "Espacio",
            Key::Enter => "Intro",
            Key::Backspace => "Retroceso",
            Key::Delete => "Supr",
            Key::Insert => "Insert",
            Key::Escape => "Esc",
            Key::ArrowLeft => "←",
            Key::ArrowRight => "→",
            Key::ArrowUp => "↑",
            Key::ArrowDown => "↓",
            Key::PageUp => "RePág",
            Key::PageDown => "AvPág",
            Key::Home => "Inicio",
            Key::End => "Fin",
            Key::Tab => "Tab",
            k => k.symbol_or_name(),
        });
        s
    }

    fn matches(&self, key: Key, m: Modifiers) -> bool {
        self.key == key && self.ctrl == (m.ctrl || m.command) && self.shift == m.shift && self.alt == m.alt
    }

    /// Sin Ctrl ni Alt y no es tecla de función: escribe texto, no vale en un cuadro de texto.
    pub fn types_text(&self) -> bool {
        !self.ctrl && !self.alt && !matches!(self.key, Key::F1 | Key::F2 | Key::F3 | Key::F4 | Key::F5 | Key::F6 | Key::F7 | Key::F8 | Key::F9 | Key::F10 | Key::F11 | Key::F12 | Key::Escape)
    }
}

/// Las combinaciones en uso para cada orden (por defecto + cambios del usuario).
#[derive(Clone, Default)]
pub struct Keymap {
    map: HashMap<&'static str, Vec<Combo>>,
}

impl Keymap {
    pub fn new(overrides: &HashMap<String, Vec<String>>) -> Keymap {
        let mut map = HashMap::new();
        for cmd in COMMANDS {
            let list: Vec<Combo> = match overrides.get(cmd.id) {
                Some(v) => v.iter().filter_map(|s| Combo::parse(s)).collect(),
                None => cmd.defaults.iter().filter_map(|s| Combo::parse(s)).collect(),
            };
            map.insert(cmd.id, list);
        }
        Keymap { map }
    }

    pub fn combos(&self, id: &str) -> &[Combo] {
        self.map.get(id).map(Vec::as_slice).unwrap_or(&[])
    }

    /// «Ctrl+P · F1», o vacío si la orden no tiene atajo.
    pub fn hint(&self, id: &str) -> String {
        self.combos(id).iter().map(Combo::display).collect::<Vec<_>>().join(" · ")
    }

    /// ¿Se pulsó alguna combinación de `id`? Si es así, se consume la pulsación.
    pub fn pressed(&self, i: &mut InputState, id: &str, text_focus: bool) -> bool {
        let combos = self.combos(id);
        let pos = i.events.iter().position(|e| match e {
            Event::Key { key, pressed: true, modifiers, .. } => combos.iter().any(|c| c.matches(*key, *modifiers) && !(text_focus && c.types_text())),
            _ => false,
        });
        match pos {
            Some(p) => {
                i.events.remove(p);
                true
            }
            None => false,
        }
    }

    /// La orden que ya usa `combo` (para avisar de choques), sin contar `except`.
    pub fn owner(&self, combo: Combo, except: &str) -> Option<&'static Command> {
        COMMANDS.iter().find(|c| c.id != except && self.combos(c.id).contains(&combo))
    }
}

/// Lo que se guarda en config.json: solo las órdenes que difieren de su valor por defecto.
pub fn overrides_from(km: &Keymap) -> HashMap<String, Vec<String>> {
    let mut out = HashMap::new();
    for cmd in COMMANDS {
        let now: Vec<String> = km.combos(cmd.id).iter().map(Combo::store).collect();
        let def: Vec<String> = cmd.defaults.iter().filter_map(|s| Combo::parse(s)).map(|c| c.store()).collect();
        if now != def {
            out.insert(cmd.id.to_string(), now);
        }
    }
    out
}

impl Keymap {
    pub fn set(&mut self, id: &'static str, combos: Vec<Combo>) {
        self.map.insert(id, combos);
    }
}

/// La primera combinación pulsada en este fotograma (para grabar un atajo nuevo).
pub fn capture(i: &mut InputState) -> Option<Combo> {
    let pos = i.events.iter().position(|e| matches!(e, Event::Key { pressed: true, .. }))?;
    let Event::Key { key, modifiers, .. } = i.events.remove(pos) else { return None };
    Some(Combo { ctrl: modifiers.ctrl || modifiers.command, shift: modifiers.shift, alt: modifiers.alt, key })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_atajos_se_leen_y_se_escriben_igual() {
        for cmd in COMMANDS {
            for d in cmd.defaults {
                let c = Combo::parse(d).unwrap_or_else(|| panic!("no se entiende {d}"));
                assert_eq!(Combo::parse(&c.store()), Some(c), "{d}");
            }
        }
        assert_eq!(Combo::parse("Ctrl+Mayús+N").unwrap().display(), "Ctrl+Mayús+N");
        assert_eq!(Combo::parse("Alt+Left").unwrap().display(), "Alt+←");
        assert!(Combo::parse("Hiper+K").is_none());
    }

    #[test]
    fn los_atajos_por_defecto_no_chocan() {
        let km = Keymap::new(&HashMap::new());
        for cmd in COMMANDS {
            for c in km.combos(cmd.id) {
                assert!(km.owner(*c, cmd.id).is_none(), "{} choca en {}", c.store(), cmd.id);
            }
        }
        assert!(overrides_from(&km).is_empty());
    }

    #[test]
    fn un_cambio_se_guarda_solo() {
        let mut o = HashMap::new();
        o.insert("goto".to_string(), vec!["Ctrl+G".to_string()]);
        o.insert("quit".to_string(), vec![]);
        let km = Keymap::new(&o);
        assert_eq!(km.hint("goto"), "Ctrl+G");
        assert_eq!(km.hint("quit"), "");
        assert_eq!(overrides_from(&km), o);
    }
}
