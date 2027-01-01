//! Deshacer y rehacer (Ctrl+Z / Ctrl+Y) de lo que hace el propio explorador: cambiar nombres,
//! crear carpetas, copiar y mover. Lo que va a la Papelera se recupera desde la Papelera.

use std::path::PathBuf;

use crate::win::shell::{self, FileOp};

#[derive(Clone, Debug)]
pub enum UndoOp {
    /// (antes, después) de cada nombre cambiado.
    Renamed(Vec<(PathBuf, PathBuf)>),
    Created(PathBuf),
    /// (origen, destino) de cada elemento movido.
    Moved(Vec<(PathBuf, PathBuf)>),
    /// (origen, copia) de cada elemento copiado.
    Copied(Vec<(PathBuf, PathBuf)>),
    /// Un ZIP extraído en la carpeta `dest`.
    Extracted { zip: PathBuf, dest: PathBuf },
    /// Elementos de dentro de un comprimido (`items`, rutas virtuales) extraídos como `dest`.
    ExtractedItems { items: Vec<PathBuf>, dest: Vec<PathBuf> },
    /// `sources` comprimidos en `zip`.
    Compressed { sources: Vec<PathBuf>, zip: PathBuf, pack: crate::archive::Pack },
    /// Enviado a la Papelera con la nuestra: se puede sacar de ahí.
    Trashed(Vec<crate::win::trash::Trashed>),
}

impl UndoOp {
    pub fn describe(&self) -> String {
        let n = |v: &Vec<(PathBuf, PathBuf)>| v.len();
        match self {
            UndoOp::Renamed(v) if v.len() == 1 => "cambio de nombre".into(),
            UndoOp::Renamed(v) => format!("cambio de nombre de {} elementos", n(v)),
            UndoOp::Created(_) => "nueva carpeta".into(),
            UndoOp::Moved(v) => format!("mover {} elemento(s)", n(v)),
            UndoOp::Copied(v) => format!("copiar {} elemento(s)", n(v)),
            UndoOp::Extracted { .. } | UndoOp::ExtractedItems { .. } => "extraer".into(),
            UndoOp::Compressed { .. } => "comprimir".into(),
            UndoOp::Trashed(v) if v.len() == 1 => "envío a la Papelera".into(),
            UndoOp::Trashed(v) => format!("envío a la Papelera de {} elementos", v.len()),
        }
    }

    /// Dónde quedan los elementos después de hacer (`true`) o deshacer (`false`) la operación.
    pub fn result_paths(&self, done: bool) -> Vec<PathBuf> {
        match self {
            UndoOp::Renamed(v) | UndoOp::Moved(v) => v.iter().map(|(a, b)| if done { b.clone() } else { a.clone() }).collect(),
            UndoOp::Copied(v) => if done { v.iter().map(|(_, c)| c.clone()).collect() } else { v.iter().map(|(a, _)| a.clone()).collect() },
            UndoOp::Created(p) => if done { vec![p.clone()] } else { Vec::new() },
            UndoOp::Extracted { zip, dest } => vec![if done { dest.clone() } else { zip.clone() }],
            UndoOp::ExtractedItems { items, dest } => if done { dest.clone() } else { items.first().and_then(|i| crate::archive::split(i)).map(|(a, _)| a).into_iter().collect() },
            UndoOp::Compressed { sources, zip, .. } => if done { vec![zip.clone()] } else { sources.clone() },
            UndoOp::Trashed(v) => if done { Vec::new() } else { v.iter().map(|t| t.original.clone()).collect() },
        }
    }

    /// Deshace (`redo == false`) o rehace la operación. Bloqueante: llamar desde un hilo de trabajo.
    pub fn run(&self, redo: bool) -> Result<(), String> {
        let swap = |v: &[(PathBuf, PathBuf)]| -> Vec<(PathBuf, PathBuf)> { v.iter().map(|(a, b)| (b.clone(), a.clone())).collect() };
        match (self, redo) {
            (UndoOp::Renamed(v), _) => {
                let pairs = if redo { v.clone() } else { swap(v) };
                rename_all(&pairs)
            }
            (UndoOp::Created(p), false) if p.is_file() => match std::fs::metadata(p).map(|m| m.len() == 0) {
                Ok(true) => shell::recycle(std::slice::from_ref(p)),
                Ok(false) => Err("El documento ya tiene contenido: no se deshace".into()),
                Err(e) => Err(format!("No se pudo deshacer: {e}")),
            },
            (UndoOp::Created(p), false) => {
                // Solo si sigue vacía: deshacer no debe tirar lo que se haya metido dentro.
                match std::fs::read_dir(p).map(|mut d| d.next().is_none()) {
                    Ok(true) => shell::recycle(std::slice::from_ref(p)),
                    Ok(false) => Err("La carpeta ya no está vacía: no se deshace".into()),
                    Err(e) => Err(format!("No se pudo deshacer: {e}")),
                }
            }
            (UndoOp::Created(p), true) => {
                // Lo que se crea con nombre de documento («….txt») era un documento de texto.
                let r = if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt")) { std::fs::File::create_new(p).map(|_| ()) } else { std::fs::create_dir(p) };
                r.map_err(|e| format!("No se pudo rehacer: {e}"))
            }
            (UndoOp::Moved(v), false) => shell::file_op_pairs(FileOp::Move, &swap(v)),
            (UndoOp::Moved(v), true) => shell::file_op_pairs(FileOp::Move, v),
            (UndoOp::Copied(v), false) => {
                let copies: Vec<PathBuf> = v.iter().map(|(_, c)| c.clone()).filter(|c| c.exists()).collect();
                shell::recycle(&copies)
            }
            (UndoOp::Copied(v), true) => shell::file_op_pairs(FileOp::Copy, v),
            // Lo creado se manda a la Papelera (se puede recuperar de allí).
            (UndoOp::Extracted { dest, .. }, false) => shell::recycle(std::slice::from_ref(dest)),
            (UndoOp::Extracted { zip, dest }, true) => crate::archive::extract_to(zip, dest, &Default::default()),
            (UndoOp::ExtractedItems { dest, .. }, false) => {
                let there: Vec<PathBuf> = dest.iter().filter(|d| d.exists()).cloned().collect();
                shell::recycle(&there)
            }
            // «Extraer aquí» de un comprimido entero: se vuelve a extraer.
            (UndoOp::ExtractedItems { items, .. }, true) if items.len() == 1 && crate::archive::split(&items[0]).is_some_and(|(_, inner)| inner.is_empty()) => crate::archive::extract_here(&items[0], &Default::default()).map(|_| ()),
            (UndoOp::ExtractedItems { items, dest }, true) => match dest.first().and_then(|d| d.parent()) {
                Some(dir) => crate::archive::extract_items(items, dir, &Default::default()).map(|_| ()),
                None => Ok(()),
            },
            (UndoOp::Trashed(v), false) => crate::win::trash::restore(v),
            (UndoOp::Trashed(v), true) => crate::win::trash::retrash(v),
            (UndoOp::Compressed { zip, .. }, false) => shell::recycle(std::slice::from_ref(zip)),
            (UndoOp::Compressed { sources, zip, pack }, true) => crate::archive::compress_with(sources, zip, pack, &Default::default()),
        }
    }
}

/// Cambia varios nombres a la vez sin pisarse: si un destino es el origen de otro (A→B, B→A),
/// se pasa antes por un nombre temporal.
pub fn rename_all(pairs: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    use crate::win::wide::long_path;
    let sources: std::collections::HashSet<&PathBuf> = pairs.iter().map(|(a, _)| a).collect();
    let mut staged = Vec::new();
    for (i, (from, to)) in pairs.iter().enumerate() {
        if from == to {
            continue;
        }
        let same_ignoring_case = from.to_string_lossy().to_lowercase() == to.to_string_lossy().to_lowercase();
        if sources.contains(to) || same_ignoring_case {
            let tmp = from.with_file_name(format!(".~exr{}-{i}", std::process::id()));
            std::fs::rename(long_path(from), long_path(&tmp)).map_err(|e| format!("{}: {e}", from.display()))?;
            staged.push((tmp, to.clone()));
        } else {
            if to.exists() {
                return Err(format!("Ya existe \"{}\"", to.file_name().unwrap_or_default().to_string_lossy()));
            }
            std::fs::rename(long_path(from), long_path(to)).map_err(|e| format!("{}: {e}", from.display()))?;
        }
    }
    for (tmp, to) in staged {
        std::fs::rename(long_path(&tmp), long_path(&to)).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_swap_and_undo() {
        let d = std::env::temp_dir().join(format!("exr-undo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.txt"), "A").unwrap();
        std::fs::write(d.join("b.txt"), "B").unwrap();
        // Intercambio: a→b y b→a.
        let op = UndoOp::Renamed(vec![(d.join("a.txt"), d.join("b.txt")), (d.join("b.txt"), d.join("a.txt"))]);
        op.run(true).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "B");
        op.run(false).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "A");
        // Solo mayúsculas.
        let op = UndoOp::Renamed(vec![(d.join("a.txt"), d.join("A.TXT"))]);
        op.run(true).unwrap();
        assert!(std::fs::read_dir(&d).unwrap().any(|e| e.unwrap().file_name() == "A.TXT"));
        // No pisa un archivo que ya existe.
        assert!(rename_all(&[(d.join("A.TXT"), d.join("b.txt"))]).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
