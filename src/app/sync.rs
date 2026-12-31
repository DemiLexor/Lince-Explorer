//! Sincronizar los dos lados de la vista doble en un paso (Ctrl+Mayús+Y): de izquierda a
//! derecha, al revés o en los dos sentidos. Recorre las dos carpetas enteras (con sus
//! subcarpetas), enseña lo que va a hacer y lo hace con la cola de copias (reemplazando).
//! Lo que es más nuevo en el destino se deja, salvo en modo espejo, que además manda a la
//! Papelera lo que sobra.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use egui::{self, Align2, RichText, vec2};

use super::ui::{body, mac_button, semibold};
use super::undo::UndoOp;
use super::{ExplorerApp, Msg, spawn};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    LeftToRight,
    RightToLeft,
    Both,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// (origen, destino, bytes, archivos)
    pub copies: Vec<(PathBuf, PathBuf, u64, u64)>,
    /// Lo que sobra en el destino (solo en espejo): a la Papelera.
    pub removes: Vec<PathBuf>,
    /// Más nuevos en el destino: se dejan.
    pub kept: usize,
    /// Un archivo en un lado y una carpeta con el mismo nombre en el otro.
    pub clashes: Vec<PathBuf>,
}

impl Plan {
    pub fn bytes(&self) -> u64 {
        self.copies.iter().map(|c| c.2).sum()
    }
    pub fn files(&self) -> u64 {
        self.copies.iter().map(|c| c.3).sum()
    }
}

pub struct SyncDlg {
    pub left: PathBuf,
    pub right: PathBuf,
    pub way: Way,
    pub mirror: bool,
    /// Lo que se calculó para (way, mirror) == `plan_for`.
    pub plan: Option<Plan>,
    pub plan_for: Option<(Way, bool)>,
    pub generation: u64,
}

struct Info {
    name: String,
    dir: bool,
    size: u64,
    /// Milisegundos desde 1970.
    time: i64,
}

fn list(dir: &Path) -> HashMap<String, Info> {
    let mut out = HashMap::new();
    let Ok(rd) = std::fs::read_dir(crate::win::wide::long_path(dir)) else { return out };
    for e in rd.flatten() {
        let Ok(m) = e.metadata() else { continue };
        let name = e.file_name().to_string_lossy().into_owned();
        let time = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64);
        // Los enlaces de carpeta no se recorren (podrían dar vueltas).
        let dir = m.is_dir() && !m.file_type().is_symlink();
        out.insert(name.to_lowercase(), Info { name, dir, size: m.len(), time });
    }
    out
}

fn tree_size(p: &Path) -> (u64, u64) {
    let (mut b, mut f) = (0, 0);
    for i in list(p).into_values() {
        if i.dir {
            let (x, y) = tree_size(&p.join(&i.name));
            b += x;
            f += y;
        } else {
            b += i.size;
            f += 1;
        }
    }
    (b, f)
}

/// Lo que hay que hacer para llevar `src` a `dst` (un sentido).
fn one_way(src: &Path, dst: &Path, mirror: bool, plan: &mut Plan) {
    let a = list(src);
    let b = list(dst);
    for (key, x) in &a {
        let from = src.join(&x.name);
        match b.get(key) {
            None => {
                let (bytes, files) = if x.dir { tree_size(&from) } else { (x.size, 1) };
                plan.copies.push((from, dst.join(&x.name), bytes, files));
            }
            Some(y) if x.dir != y.dir => plan.clashes.push(from),
            Some(y) if x.dir => one_way(&from, &dst.join(&y.name), mirror, plan),
            Some(y) => {
                let newer = x.time - y.time > 2000;
                let older = y.time - x.time > 2000;
                if newer || (!older && x.size != y.size) || (older && mirror) {
                    plan.copies.push((from, dst.join(&y.name), x.size, 1));
                } else if older {
                    plan.kept += 1;
                }
            }
        }
    }
    if mirror {
        for (key, y) in &b {
            if !a.contains_key(key) {
                plan.removes.push(dst.join(&y.name));
            }
        }
    }
}

pub fn make_plan(left: &Path, right: &Path, way: Way, mirror: bool) -> Plan {
    let mut plan = Plan::default();
    match way {
        Way::LeftToRight => one_way(left, right, mirror, &mut plan),
        Way::RightToLeft => one_way(right, left, mirror, &mut plan),
        Way::Both => {
            one_way(left, right, false, &mut plan);
            let mut back = Plan::default();
            one_way(right, left, false, &mut back);
            // Lo de misma fecha y otro tamaño saldría en los dos sentidos: no se toca.
            let there: std::collections::HashSet<(PathBuf, PathBuf)> = plan.copies.iter().map(|c| (c.0.clone(), c.1.clone())).collect();
            let twice: std::collections::HashSet<(PathBuf, PathBuf)> = back.copies.iter().filter(|c| there.contains(&(c.1.clone(), c.0.clone()))).map(|c| (c.1.clone(), c.0.clone())).collect();
            plan.copies.retain(|c| !twice.contains(&(c.0.clone(), c.1.clone())));
            back.copies.retain(|c| !twice.contains(&(c.1.clone(), c.0.clone())));
            plan.copies.extend(back.copies);
            plan.clashes.extend(twice.into_iter().map(|t| t.0));
            plan.kept = 0;
        }
    }
    plan
}

impl ExplorerApp {
    pub(super) fn open_sync(&mut self) {
        let Some(pair) = self.split else {
            self.notify("Abre la vista doble (Ctrl+D) con las dos carpetas que quieras sincronizar", false);
            return;
        };
        let path = |id: u64| self.tabs.iter().find(|t| t.id == id).filter(|t| !t.is_search() && !crate::archive::is_inside(&t.path)).map(|t| t.path.clone());
        let (Some(left), Some(right)) = (path(pair[0]), path(pair[1])) else {
            self.notify("Para sincronizar, los dos lados tienen que ser carpetas", false);
            return;
        };
        if left == right || left.starts_with(&right) || right.starts_with(&left) {
            self.notify("Una carpeta no se puede sincronizar consigo misma ni con una de dentro", false);
            return;
        }
        self.sync = Some(SyncDlg { left, right, way: Way::LeftToRight, mirror: false, plan: None, plan_for: None, generation: 0 });
    }

    pub(super) fn sync_planned(&mut self, generation: u64, plan: Plan) {
        if let Some(d) = self.sync.as_mut()
            && d.generation == generation
        {
            d.plan = Some(plan);
        }
    }

    pub(super) fn sync_sheet(&mut self, ctx: &egui::Context) {
        let Some(d) = self.sync.as_mut() else { return };
        let want = (d.way, d.mirror && d.way != Way::Both);
        if d.plan_for != Some(want) {
            d.plan_for = Some(want);
            d.plan = None;
            d.generation += 1;
            let (l, r, g, tx, c) = (d.left.clone(), d.right.clone(), d.generation, self.tx.clone(), self.ctx.clone());
            spawn("planear sincronización", move || {
                let p = make_plan(&l, &r, want.0, want.1);
                let _ = tx.send(Msg::SyncPlan(g, p));
                c.request_repaint();
            });
        }
        let pal = self.pal.clone();
        let (mut go, mut close) = (false, false);
        egui::Window::new("Sincronizar")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
            .show(ctx, |ui| {
                ui.set_width(460.0);
                ui.label(RichText::new("Sincronizar los dos lados").font(semibold(13.5)).color(pal.text));
                ui.add_space(6.0);
                let short = |p: &Path| p.display().to_string();
                ui.label(RichText::new(format!("Izquierda: {}", short(&d.left))).font(body(11.5)).color(pal.text2));
                ui.label(RichText::new(format!("Derecha: {}", short(&d.right))).font(body(11.5)).color(pal.text2));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut d.way, Way::LeftToRight, "Izquierda → derecha");
                    ui.selectable_value(&mut d.way, Way::RightToLeft, "Derecha → izquierda");
                    ui.selectable_value(&mut d.way, Way::Both, "⇄ Los dos sentidos");
                });
                if d.way != Way::Both {
                    ui.checkbox(&mut d.mirror, "Espejo: dejar el destino idéntico (lo que sobra va a la Papelera)");
                } else {
                    ui.label(RichText::new("En cada lado queda lo más nuevo de los dos; no se borra nada.").font(body(11.0)).color(pal.text3));
                }
                ui.add_space(8.0);
                match &d.plan {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new("Comparando las dos carpetas…").font(body(12.0)).color(pal.text2));
                        });
                    }
                    Some(p) => {
                        if p.copies.is_empty() && p.removes.is_empty() {
                            ui.label(RichText::new("Ya están sincronizadas: no hay nada que hacer.").font(body(12.0)).color(pal.text));
                        } else {
                            ui.label(RichText::new(format!("Copiar {} archivo(s) · {}", p.files(), crate::core::format::size_human(p.bytes()))).font(body(12.0)).color(pal.text));
                            if !p.removes.is_empty() {
                                ui.label(RichText::new(format!("A la Papelera: {} elemento(s)", p.removes.len())).font(body(12.0)).color(egui::Color32::from_rgb(220, 70, 60)));
                            }
                        }
                        if p.kept > 0 {
                            ui.label(RichText::new(format!("Se dejan {} archivo(s) más nuevos en el destino", p.kept)).font(body(11.5)).color(pal.text2));
                        }
                        if !p.clashes.is_empty() {
                            ui.label(RichText::new(format!("No se tocan {} con conflicto (archivo/carpeta o misma fecha y otro tamaño)", p.clashes.len())).font(body(11.5)).color(egui::Color32::from_rgb(230, 140, 30)));
                        }
                        egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                            let base = |p: &Path| p.strip_prefix(&d.left).or_else(|_| p.strip_prefix(&d.right)).map(Path::to_path_buf).unwrap_or_else(|_| p.to_path_buf());
                            for c in p.copies.iter().take(200) {
                                let arrow = if c.1.starts_with(&d.right) { "→" } else { "←" };
                                ui.label(RichText::new(format!("{arrow} {}", base(&c.0).display())).font(body(11.0)).color(pal.text2));
                            }
                            for r in p.removes.iter().take(200) {
                                ui.label(RichText::new(format!("✕ {}", base(r).display())).font(body(11.0)).color(egui::Color32::from_rgb(220, 70, 60)));
                            }
                        });
                    }
                }
                ui.add_space(12.0);
                let ok = d.plan.as_ref().is_some_and(|p| !p.copies.is_empty() || !p.removes.is_empty());
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled_ui(ok, |ui| mac_button(ui, &pal, "Sincronizar", true)).inner.clicked() {
                            go = true;
                        }
                        if mac_button(ui, &pal, "Cancelar", false).clicked() {
                            close = true;
                        }
                    });
                });
                let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                go |= enter && ok;
                close |= esc;
            });
        if close {
            self.sync = None;
        } else if go {
            let d = self.sync.take().unwrap();
            let Some(p) = d.plan else { return };
            if !p.copies.is_empty() {
                let (sources, targets): (Vec<PathBuf>, Vec<PathBuf>) = p.copies.iter().map(|c| (c.0.clone(), c.1.clone())).unzip();
                let dest = if d.way == Way::RightToLeft { d.left.clone() } else { d.right.clone() };
                self.ops.push_sync(sources, targets, dest);
            }
            if !p.removes.is_empty() {
                let tx = self.tx.clone();
                let paths = p.removes;
                spawn("papelera", move || {
                    super::com_init();
                    match crate::win::shell::recycle_tracked(&paths) {
                        Ok(done) => {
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
            self.notify("Sincronizando…", false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{Duration, SystemTime};

    fn put(p: &Path, text: &str, age_s: u64) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
        let f = fs::File::options().write(true).open(p).unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(age_s)).unwrap();
    }

    #[test]
    fn planea_en_cada_sentido() {
        let root = std::env::temp_dir().join(format!("explo-sync-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (l, r) = (root.join("izq"), root.join("der"));
        put(&l.join("solo_izq.txt"), "a", 100);
        put(&l.join("sub/nuevo.txt"), "nuevo", 10);
        put(&r.join("sub/nuevo.txt"), "viejo", 1000);
        put(&l.join("sub/viejo.txt"), "x", 1000);
        put(&r.join("sub/viejo.txt"), "y", 10);
        put(&r.join("solo_der/dentro.txt"), "zz", 100);
        put(&l.join("carpeta_nueva/a/b.txt"), "123", 100);

        let p = make_plan(&l, &r, Way::LeftToRight, false);
        let mut names: Vec<String> = p.copies.iter().map(|c| c.0.strip_prefix(&l).unwrap().display().to_string()).collect();
        names.sort();
        assert_eq!(names, ["carpeta_nueva", "solo_izq.txt", "sub\\nuevo.txt"]);
        assert_eq!(p.files(), 3);
        assert_eq!(p.kept, 1);
        assert!(p.removes.is_empty());

        let p = make_plan(&l, &r, Way::LeftToRight, true);
        assert_eq!(p.copies.len(), 4); // también el viejo.txt, aunque el destino sea más nuevo
        assert_eq!(p.removes, vec![r.join("solo_der")]);

        let p = make_plan(&l, &r, Way::Both, false);
        let mut names: Vec<String> = p.copies.iter().map(|c| c.0.strip_prefix(&root).unwrap().display().to_string()).collect();
        names.sort();
        assert_eq!(names, ["der\\solo_der", "der\\sub\\viejo.txt", "izq\\carpeta_nueva", "izq\\solo_izq.txt", "izq\\sub\\nuevo.txt"]);
        assert!(p.removes.is_empty());
        let _ = fs::remove_dir_all(&root);
    }
}
