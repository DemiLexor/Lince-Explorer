//! Cambios dentro de un comprimido desde la interfaz: pegar o soltar archivos, nueva carpeta,
//! cambiar el nombre (F2) y eliminar (Supr), en ZIP, 7z y tar. Se hacen en un hilo y al terminar
//! se vuelven a listar las pestañas que lo muestran.

use std::path::{Path, PathBuf};

use super::{ExplorerApp, Msg, spawn};
use crate::archive::edit::{Edit, editable};

/// Si `p` es una carpeta (o la raíz) de un comprimido que se puede cambiar: (comprimido, ruta dentro).
pub(super) fn editable_target(p: &Path) -> Option<(PathBuf, String)> {
    let (archive, inner) = crate::archive::split(p)?;
    editable(&archive).then_some((archive, inner))
}

impl ExplorerApp {
    pub(super) fn archive_edit(&mut self, archive: PathBuf, edit: Edit, select: Option<String>) {
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let name = archive.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.notify(format!("Actualizando «{name}»…"), false);
        spawn("editar comprimido", move || {
            let r = crate::archive::edit::apply(&archive, &edit, &Default::default());
            let _ = tx.send(match r {
                Ok(()) => Msg::ArchiveEdited(archive, select),
                Err(e) => Msg::OpDone(Err(format!("«{name}»: {e}"))),
            });
            ctx.request_repaint();
        });
    }

    pub(super) fn archive_edited(&mut self, archive: PathBuf, select: Option<String>) {
        let name = archive.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.notify(format!("«{name}» actualizado"), false);
        for i in 0..self.tabs.len() {
            let inside = crate::archive::split(&self.tabs[i].path).is_some_and(|(a, _)| a == archive);
            if inside {
                if let Some(s) = &select {
                    self.tabs[i].reselect = vec![s.clone()];
                }
                self.load(i);
            }
        }
    }

    /// Lo que se pegó o soltó en una carpeta de un comprimido: se añade.
    pub(super) fn add_to_archive(&mut self, files: Vec<PathBuf>, target: &Path) -> bool {
        let Some((archive, into)) = editable_target(target) else { return false };
        if files.iter().any(|f| crate::archive::is_inside(f) || *f == archive) {
            self.notify("No se puede meter un comprimido dentro de sí mismo", true);
            return true;
        }
        let select = (files.len() == 1).then(|| files[0].file_name().map(|n| n.to_string_lossy().into_owned())).flatten();
        self.archive_edit(archive, Edit::Add { files, into }, select);
        true
    }

    /// Nueva carpeta en la carpeta del comprimido que se está viendo.
    pub(super) fn archive_new_folder(&mut self) -> bool {
        let Some((archive, inner)) = editable_target(&self.tab().path.clone()) else { return false };
        let names: Vec<String> = self.tab().items.iter().map(|it| it.entry.name.to_lowercase()).collect();
        let mut name = "Nueva carpeta".to_string();
        let mut n = 2;
        while names.contains(&name.to_lowercase()) {
            name = format!("Nueva carpeta ({n})");
            n += 1;
        }
        let path = if inner.is_empty() { name.clone() } else { format!("{inner}/{name}") };
        self.archive_edit(archive, Edit::NewFolder(path), Some(name));
        true
    }

    /// Cambiar el nombre de algo de dentro.
    pub(super) fn archive_rename(&mut self, old: &Path, new_name: &str) -> bool {
        let Some((archive, inner)) = crate::archive::split(old) else { return false };
        if inner.is_empty() {
            return false;
        }
        if !editable(&archive) {
            self.notify("Este comprimido solo se puede leer", true);
            return true;
        }
        let to = match inner.rsplit_once('/') {
            Some((dir, _)) => format!("{dir}/{new_name}"),
            None => new_name.to_string(),
        };
        self.archive_edit(archive, Edit::Rename(inner, to), Some(new_name.to_string()));
        true
    }

    /// Quitar del comprimido (lo confirma antes el diálogo de eliminar).
    pub(super) fn archive_delete(&mut self, paths: &[PathBuf]) -> bool {
        let Some((archive, _)) = paths.first().and_then(|p| crate::archive::split(p)) else { return false };
        let inners: Vec<String> = paths.iter().filter_map(|p| crate::archive::split(p)).filter(|(a, i)| *a == archive && !i.is_empty()).map(|(_, i)| i).collect();
        if inners.is_empty() {
            return false;
        }
        self.archive_edit(archive, Edit::Delete(inners), None);
        true
    }
}
