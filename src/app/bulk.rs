//! Cambiar el nombre de varios elementos a la vez (F2 con varios seleccionados), como «Cambiar
//! el nombre de N elementos…» del Finder: reemplazar texto, añadir delante o detrás y numerar.
//! Se ve el resultado antes de aplicar, se comprueban los choques y se puede deshacer.

use std::collections::HashSet;
use std::path::PathBuf;

use egui::{self, Align2, Key, RichText, vec2};

use super::ui::{body, semibold, wide_button};
use super::undo::{UndoOp, rename_all};
use super::{ExplorerApp, Msg, spawn};

#[derive(Clone, Debug, Default)]
pub struct BulkOpts {
    pub find: String,
    pub replace: String,
    pub prefix: String,
    pub suffix: String,
    /// Si no está vacío, sustituye el nombre entero (sin la extensión).
    pub base: String,
    pub number: bool,
    pub start: u32,
}

pub struct BulkRename {
    pub paths: Vec<PathBuf>,
    pub opts: BulkOpts,
    pub first: bool,
}

fn split_ext(name: &str, is_dir: bool) -> (&str, &str) {
    if is_dir {
        return (name, "");
    }
    match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    }
}

/// Reemplaza sin distinguir mayúsculas (como el Finder).
fn replace_ci(s: &str, find: &str, with: &str) -> String {
    if find.is_empty() {
        return s.to_string();
    }
    let lower = s.to_lowercase();
    let f = find.to_lowercase();
    // Solo es seguro trabajar por índices si pasar a minúsculas no cambia las longitudes.
    if lower.len() != s.len() {
        return s.replace(find, with);
    }
    let mut out = String::new();
    let mut last = 0;
    for (i, _) in lower.match_indices(&f) {
        out.push_str(&s[last..i]);
        out.push_str(with);
        last = i + f.len();
    }
    out.push_str(&s[last..]);
    out
}

/// Los nombres nuevos, en el mismo orden. `items` = (nombre, es carpeta).
pub fn new_names(items: &[(String, bool)], o: &BulkOpts) -> Vec<String> {
    let last = o.start as usize + items.len().saturating_sub(1);
    let digits = last.to_string().len();
    items
        .iter()
        .enumerate()
        .map(|(k, (name, is_dir))| {
            let (stem, ext) = split_ext(name, *is_dir);
            let mut s = if o.base.trim().is_empty() { stem.to_string() } else { o.base.clone() };
            s = replace_ci(&s, &o.find, &o.replace);
            s = format!("{}{}{}", o.prefix, s, o.suffix);
            if o.number || !o.base.trim().is_empty() {
                let n = o.start as usize + k;
                s = if s.is_empty() { format!("{n:0digits$}") } else { format!("{s} {n:0digits$}") };
            }
            format!("{}{ext}", s.trim_end_matches([' ', '.']))
        })
        .collect()
}

/// Qué impide aplicar el cambio, si algo.
pub fn problem(paths: &[PathBuf], names: &[String]) -> Option<String> {
    let mut seen = HashSet::new();
    let ours: HashSet<String> = paths.iter().map(|p| p.to_string_lossy().to_lowercase()).collect();
    for (p, n) in paths.iter().zip(names) {
        if n.trim().is_empty() {
            return Some("Un nombre quedaría vacío".into());
        }
        if n.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
            return Some("Un nombre no puede contener \\ / : * ? \" < > |".into());
        }
        let target = p.with_file_name(n);
        let key = target.to_string_lossy().to_lowercase();
        if !seen.insert(key.clone()) {
            return Some(format!("«{n}» se repetiría"));
        }
        if !ours.contains(&key) && target.exists() {
            return Some(format!("Ya existe «{n}»"));
        }
    }
    None
}

impl ExplorerApp {
    pub(super) fn bulk_dialog(&mut self, ctx: &egui::Context) {
        let Some(b) = self.bulk.as_mut() else { return };
        let pal = self.pal.clone();
        let items: Vec<(String, bool)> = b.paths.iter().map(|p| (p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), p.is_dir())).collect();
        let names = new_names(&items, &b.opts);
        let issue = problem(&b.paths, &names);
        let changed = items.iter().zip(&names).filter(|((a, _), b)| a != *b).count();
        let mut decided: Option<bool> = None;
        egui::Window::new("renombrar varios")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, -30.0))
            .fixed_size(vec2(440.0, 0.0))
            .show(ctx, |ui| {
                ui.label(RichText::new(format!("Cambiar el nombre de {} elementos", b.paths.len())).font(semibold(14.0)).color(pal.text));
                ui.add_space(8.0);
                let first = std::mem::take(&mut b.first);
                egui::Grid::new("bulk").num_columns(2).spacing(vec2(10.0, 6.0)).show(ui, |ui| {
                    let field = |ui: &mut egui::Ui, label: &str, v: &mut String, hint: &str, focus: bool| {
                        ui.label(RichText::new(label).font(body(12.0)).color(pal.text2));
                        let r = ui.add(egui::TextEdit::singleline(v).hint_text(hint).desired_width(300.0));
                        if focus {
                            r.request_focus();
                        }
                        ui.end_row();
                    };
                    field(ui, "Buscar", &mut b.opts.find, "texto a reemplazar", first);
                    field(ui, "Reemplazar por", &mut b.opts.replace, "", false);
                    field(ui, "Delante", &mut b.opts.prefix, "", false);
                    field(ui, "Detrás", &mut b.opts.suffix, "", false);
                    field(ui, "Nombre nuevo", &mut b.opts.base, "vacío: conservar el nombre", false);
                    ui.label(RichText::new("Numerar").font(body(12.0)).color(pal.text2));
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut b.opts.number, "");
                        ui.label(RichText::new("desde").font(body(12.0)).color(pal.text2));
                        ui.add(egui::DragValue::new(&mut b.opts.start).range(0..=999_999));
                    });
                    ui.end_row();
                });
                ui.add_space(10.0);
                ui.label(RichText::new("Vista previa").font(semibold(12.0)).color(pal.text2));
                egui::Frame::new().fill(pal.preview_bg).corner_radius(6).inner_margin(8.0).show(ui, |ui| {
                    // Alto explícito: en una ventana fija la lista no crecería sola.
                    let h = (items.len().min(400) as f32 * 20.0).min(180.0);
                    egui::ScrollArea::vertical().min_scrolled_height(h).max_height(h).auto_shrink([false, true]).show(ui, |ui| {
                        for ((old, _), new) in items.iter().zip(&names).take(400) {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(old).font(body(11.5)).color(pal.text3));
                                ui.label(RichText::new("→").font(body(11.5)).color(pal.text3));
                                let c = if old == new { pal.text3 } else { pal.text };
                                ui.label(RichText::new(new).font(body(11.5)).color(c));
                            });
                        }
                    });
                });
                ui.add_space(6.0);
                match &issue {
                    Some(e) => ui.label(RichText::new(e).font(body(11.5)).color(egui::Color32::from_rgb(230, 70, 60))),
                    None => ui.label(RichText::new(format!("Cambian {changed} nombres · Ctrl+Z lo deshace")).font(body(11.5)).color(pal.text3)),
                };
                ui.add_space(10.0);
                ui.columns(2, |c| {
                    if wide_button(&mut c[0], &pal, "Cancelar", false).clicked() || c[0].input(|i| i.key_pressed(Key::Escape)) {
                        decided = Some(false);
                    }
                    let ok = issue.is_none() && changed > 0;
                    let r = c[1].add_enabled_ui(ok, |ui| wide_button(ui, &pal, "Cambiar nombres", true)).inner;
                    if ok && (r.clicked() || c[1].input(|i| i.key_pressed(Key::Enter))) {
                        decided = Some(true);
                    }
                });
            });
        match decided {
            Some(true) => {
                let b = self.bulk.take().unwrap();
                let pairs: Vec<(PathBuf, PathBuf)> = b.paths.iter().zip(&names).filter(|(p, n)| p.file_name().is_some_and(|f| f.to_string_lossy() != n.as_str())).map(|(p, n)| (p.clone(), p.with_file_name(n))).collect();
                for (a, z) in &pairs {
                    self.tags.renamed(a, z);
                    crate::identity::renamed(a, z);
                }
                let tx = self.tx.clone();
                spawn("renombrar", move || match rename_all(&pairs) {
                    Ok(()) => {
                        let n = pairs.len();
                        let _ = tx.send(Msg::Undoable(UndoOp::Renamed(pairs)));
                        let _ = tx.send(Msg::Info(format!("{n} nombres cambiados")));
                    }
                    Err(e) => {
                        let _ = tx.send(Msg::OpDone(Err(e)));
                    }
                });
                let t = self.tab_mut();
                t.reselect = names;
            }
            Some(false) => self.bulk = None,
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn it(v: &[&str]) -> Vec<(String, bool)> {
        v.iter().map(|s| (s.to_string(), false)).collect()
    }

    #[test]
    fn names() {
        let o = BulkOpts { find: "IMG".into(), replace: "Foto".into(), ..Default::default() };
        assert_eq!(new_names(&it(&["img_01.JPG", "IMG_02.jpg"]), &o), ["Foto_01.JPG", "Foto_02.jpg"]);
        let o = BulkOpts { base: "Vacaciones".into(), start: 1, ..Default::default() };
        let v: Vec<(String, bool)> = (0..12).map(|k| (format!("x{k}.png"), false)).collect();
        let n = new_names(&v, &o);
        assert_eq!(n[0], "Vacaciones 01.png");
        assert_eq!(n[11], "Vacaciones 12.png");
        let o = BulkOpts { prefix: "2026 - ".into(), suffix: " (final)".into(), ..Default::default() };
        assert_eq!(new_names(&[("Informe.docx".into(), false), ("Carpeta.v2".into(), true)], &o), ["2026 - Informe (final).docx", "2026 - Carpeta.v2 (final)"]);
        assert_eq!(new_names(&it(&[".gitignore"]), &BulkOpts { suffix: "_x".into(), ..Default::default() }), [".gitignore_x"]);
    }

    #[test]
    fn problems() {
        let d = std::env::temp_dir();
        let p = vec![d.join("exr-a-none.txt"), d.join("exr-b-none.txt")];
        assert!(problem(&p, &["x.txt".into(), "X.TXT".into()]).is_some());
        assert!(problem(&p, &["a:b".into(), "c".into()]).is_some());
        // Intercambiar dos nombres entre sí no es un choque.
        assert!(problem(&p, &["exr-b-none.txt".into(), "exr-a-none.txt".into()]).is_none());
    }
}
