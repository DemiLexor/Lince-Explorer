//! Comparar los dos lados de la vista doble (Mayús+F2): qué le falta al otro, qué es más nuevo,
//! más viejo o de otro tamaño. Opcionalmente se lee el contenido de los que parecen iguales.
//! Las fechas a menos de 2 s cuentan como iguales (FAT y exFAT las guardan de 2 en 2 segundos).

use std::collections::HashMap;
use std::path::PathBuf;

use egui::{self, Color32, Rect, Sense, Ui, pos2, vec2};

use super::ui::{Palette, body, semibold};
use super::{ExplorerApp, Msg, spawn};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Diff {
    /// Solo está en este lado.
    Only,
    Newer,
    Older,
    /// Misma fecha, otro tamaño.
    Size,
    /// Misma fecha y tamaño, distinto contenido.
    Content,
}

impl Diff {
    pub fn label(self) -> &'static str {
        match self {
            Diff::Only => "solo aquí",
            Diff::Newer => "más nuevo",
            Diff::Older => "más viejo",
            Diff::Size => "otro tamaño",
            Diff::Content => "distinto",
        }
    }
    pub fn color(self, pal: &Palette) -> Color32 {
        match self {
            Diff::Only => Color32::from_rgb(52, 168, 83),
            Diff::Newer => pal.accent,
            Diff::Older => Color32::from_rgb(230, 140, 30),
            Diff::Size | Diff::Content => Color32::from_rgb(220, 70, 60),
        }
    }
}

pub struct Compare {
    pub tabs: [u64; 2],
    /// (generación de cada lado) con la que se calculó: si cambia, se recalcula.
    gens: [u64; 2],
    /// Por pestaña: nombre en minúsculas → diferencia.
    pub marks: HashMap<u64, HashMap<String, Diff>>,
    /// Nombres (en minúsculas) cuyo contenido se comprobó distinto.
    content: Vec<String>,
    pub content_running: bool,
    pub content_done: bool,
}

/// La diferencia de un elemento de un lado frente al del otro.
pub fn diff_of(a: Option<(bool, u64, i64)>, b: Option<(bool, u64, i64)>) -> Option<Diff> {
    let (a_dir, a_size, a_time) = a?;
    let Some((b_dir, b_size, b_time)) = b else { return Some(Diff::Only) };
    if a_dir || b_dir {
        return (a_dir != b_dir).then_some(Diff::Only);
    }
    if (a_time - b_time).abs() > 2000 {
        return Some(if a_time > b_time { Diff::Newer } else { Diff::Older });
    }
    (a_size != b_size).then_some(Diff::Size)
}

impl ExplorerApp {
    /// Vista doble con `other` en el otro lado, comparando (para `--comparar`).
    pub fn compare_with(&mut self, other: PathBuf) {
        if self.split.is_none() {
            self.toggle_split();
        }
        let Some(pair) = self.split else { return };
        if let Some(i) = self.tabs.iter().position(|t| t.id == pair[1]) {
            self.tabs[i].path = other;
            self.load(i);
        }
        self.start_compare();
    }

    pub(super) fn start_compare(&mut self) {
        if self.split.is_none() {
            self.toggle_split();
        }
        let Some(pair) = self.split else { return };
        if self.tabs.iter().any(|t| pair.contains(&t.id) && t.is_search()) {
            self.notify("Para comparar, los dos lados tienen que ser carpetas", false);
            return;
        }
        self.compare = Some(Compare { tabs: pair, gens: [u64::MAX; 2], marks: HashMap::new(), content: Vec::new(), content_running: false, content_done: false });
        self.refresh_compare();
    }

    /// Recalcula si alguno de los dos lados se volvió a listar (o se terminó si ya no están).
    pub(super) fn refresh_compare(&mut self) {
        let Some(c) = self.compare.as_ref() else { return };
        if self.split != Some(c.tabs) && self.split.map(|[a, b]| [b, a]) != Some(c.tabs) {
            self.compare = None;
            return;
        }
        let idx: Vec<usize> = c.tabs.iter().filter_map(|id| self.tabs.iter().position(|t| t.id == *id)).collect();
        if idx.len() != 2 {
            self.compare = None;
            return;
        }
        let gens = [self.tabs[idx[0]].generation, self.tabs[idx[1]].generation];
        let loading = self.tabs[idx[0]].loading || self.tabs[idx[1]].loading;
        if gens == c.gens || loading {
            return;
        }
        let maps: Vec<HashMap<String, (bool, u64, i64)>> = idx
            .iter()
            .map(|&i| self.tabs[i].items.iter().map(|it| (it.entry.name.to_lowercase(), (it.entry.is_dir(), it.entry.size, it.entry.modified))).collect())
            .collect();
        let c = self.compare.as_mut().unwrap();
        let content: std::collections::HashSet<&String> = c.content.iter().collect();
        for k in 0..2 {
            let (mine, other) = (&maps[k], &maps[1 - k]);
            let mut m = HashMap::new();
            for (name, info) in mine {
                let d = diff_of(Some(*info), other.get(name).copied()).or_else(|| content.contains(name).then_some(Diff::Content));
                if let Some(d) = d {
                    m.insert(name.clone(), d);
                }
            }
            c.marks.insert(c.tabs[k], m);
        }
        c.gens = gens;
    }

    /// Lee los archivos que parecen iguales (misma fecha y tamaño) y marca los que no lo son.
    fn compare_content(&mut self) {
        let Some(c) = self.compare.as_mut() else { return };
        let idx: Vec<usize> = c.tabs.iter().filter_map(|id| self.tabs.iter().position(|t| t.id == *id)).collect();
        if idx.len() != 2 {
            return;
        }
        let (a, b) = (&self.tabs[idx[0]], &self.tabs[idx[1]]);
        let other: HashMap<String, u64> = b.items.iter().filter(|it| !it.entry.is_dir()).map(|it| (it.entry.name.to_lowercase(), it.entry.size)).collect();
        let marked = c.marks.get(&c.tabs[0]).cloned().unwrap_or_default();
        let pairs: Vec<(String, PathBuf, PathBuf)> = a
            .items
            .iter()
            .filter(|it| !it.entry.is_dir())
            .map(|it| it.entry.name.to_lowercase())
            .filter(|n| other.contains_key(n) && !marked.contains_key(n))
            .map(|n| {
                let an = a.items.iter().find(|it| it.entry.name.to_lowercase() == n).unwrap().entry.name.to_string();
                let bn = b.items.iter().find(|it| it.entry.name.to_lowercase() == n).unwrap().entry.name.to_string();
                (n, a.path.join(an), b.path.join(bn))
            })
            .collect();
        c.content_running = true;
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let n = pairs.len();
        spawn("comparar contenido", move || {
            use rayon::prelude::*;
            let differ: Vec<String> = pairs
                .par_iter()
                .filter(|(_, x, y)| !same_content(x, y))
                .map(|(n, _, _)| n.clone())
                .collect();
            let _ = tx.send(Msg::CompareContent(differ, n));
            ctx.request_repaint();
        });
    }

    pub(super) fn compare_content_done(&mut self, differ: Vec<String>, checked: usize) {
        let Some(c) = self.compare.as_mut() else { return };
        c.content_running = false;
        c.content_done = true;
        let n = differ.len();
        c.content = differ;
        c.gens = [u64::MAX; 2];
        self.refresh_compare();
        self.notify(format!("Contenido comparado: {checked} archivo(s), {n} distinto(s)"), false);
    }

    /// Selecciona en el lado con el foco lo que es distinto o falta en el otro.
    fn select_different(&mut self) {
        let Some(c) = self.compare.as_ref() else { return };
        let id = self.tab().id;
        let Some(m) = c.marks.get(&id).cloned() else { return };
        let t = self.tab_mut();
        t.selected.clear();
        let mut first = None;
        for &i in &t.view {
            let it = &t.items[i as usize];
            // Lo «más viejo» no hace falta copiarlo al otro lado.
            if m.get(&it.entry.name.to_lowercase()).is_some_and(|d| *d != Diff::Older) {
                t.selected.insert(i);
                first.get_or_insert(i);
            }
        }
        t.cursor = first;
        t.anchor = first;
        let n = t.selected.len();
        self.notify(format!("{n} elemento(s) seleccionados: cópialos al otro lado con Mayús+F5 o arrastrando"), false);
    }

    /// La barra de arriba mientras se compara, con el resumen y los botones.
    pub(super) fn compare_bar(&mut self, ui: &mut Ui, rect: Rect) {
        let Some(c) = self.compare.as_ref() else { return };
        let pal = self.pal.clone();
        ui.painter().rect_filled(rect, 0.0, pal.toolbar);
        ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, egui::Stroke::new(1.0, pal.sep));
        let mut counts = [0usize; 5];
        for m in c.marks.values() {
            for d in m.values() {
                counts[*d as usize] += 1;
            }
        }
        let running = c.content_running;
        let done = c.content_done;
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(12.0, 3.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.label(egui::RichText::new("Comparando").font(semibold(12.0)).color(pal.text));
        let total: usize = counts.iter().sum();
        let wide = rect.width() > 980.0;
        if total == 0 {
            child.label(egui::RichText::new(if done { "· iguales, también por dentro" } else { "· nada distinto (por nombre, fecha y tamaño)" }).font(body(12.0)).color(pal.text2));
        }
        for (k, d) in [Diff::Only, Diff::Newer, Diff::Older, Diff::Size, Diff::Content].into_iter().enumerate() {
            if counts[k] > 0 {
                let (r, _) = child.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                child.painter().circle_filled(r.center(), 4.0, d.color(&pal));
                // Con poco sitio, solo el número (el texto, al pasar el ratón).
                let text = if wide { format!("{} {}", counts[k], d.label()) } else { counts[k].to_string() };
                child.label(egui::RichText::new(text).font(body(12.0)).color(pal.text2)).on_hover_text(d.label());
            }
        }
        child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Terminar").clicked() {
                self.compare = None;
                return;
            }
            if ui.add_enabled(!running, egui::Button::new(if running { "Leyendo…" } else { "Comparar contenido" })).on_hover_text("Lee los archivos que parecen iguales para ver si lo son").clicked() {
                self.compare_content();
            }
            if ui.button("Sincronizar…").on_hover_text("Copiar lo que falta o es más nuevo, en un sentido o en los dos").clicked() {
                self.open_sync();
            }
            if ui.button("Seleccionar lo distinto").clicked() {
                self.select_different();
            }
        });
    }
}

/// Marca de un elemento en una fila de la lista: una cápsula de color con el texto.
pub(super) fn paint_mark(p: &egui::Painter, right_center: egui::Pos2, d: Diff, pal: &Palette) -> f32 {
    let g = p.layout_no_wrap(d.label().to_string(), body(10.5), Color32::WHITE);
    let r = Rect::from_min_max(pos2(right_center.x - g.size().x - 12.0, right_center.y - 8.0), pos2(right_center.x, right_center.y + 8.0));
    p.rect_filled(r, 8.0, d.color(pal));
    p.galley(pos2(r.left() + 6.0, r.center().y - g.size().y / 2.0), g, Color32::WHITE);
    r.width()
}

pub(super) fn same_content(a: &std::path::Path, b: &std::path::Path) -> bool {
    use std::io::Read;
    let (Ok(fa), Ok(fb)) = (std::fs::File::open(a), std::fs::File::open(b)) else { return false };
    let (mut ra, mut rb) = (std::io::BufReader::with_capacity(1 << 20, fa), std::io::BufReader::with_capacity(1 << 20, fb));
    let (mut ba, mut bb) = (vec![0u8; 1 << 20], vec![0u8; 1 << 20]);
    loop {
        let na = read_full(&mut ra, &mut ba);
        let nb = read_full(&mut rb, &mut bb);
        if na != nb || ba[..na] != bb[..nb] {
            return false;
        }
        if na == 0 {
            return true;
        }
    }
    fn read_full(r: &mut impl Read, buf: &mut [u8]) -> usize {
        let mut n = 0;
        while n < buf.len() {
            match r.read(&mut buf[n..]) {
                Ok(0) | Err(_) => break,
                Ok(k) => n += k,
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffs() {
        let f = |size, t| Some((false, size, t));
        assert_eq!(diff_of(f(10, 5000), None), Some(Diff::Only));
        assert_eq!(diff_of(f(10, 5000), f(10, 5000)), None);
        // FAT: 2 segundos de margen.
        assert_eq!(diff_of(f(10, 5000), f(10, 6900)), None);
        assert_eq!(diff_of(f(10, 9000), f(10, 5000)), Some(Diff::Newer));
        assert_eq!(diff_of(f(10, 5000), f(10, 9000)), Some(Diff::Older));
        assert_eq!(diff_of(f(10, 5000), f(11, 5000)), Some(Diff::Size));
        assert_eq!(diff_of(Some((true, 0, 1)), Some((true, 0, 99999))), None);
        assert_eq!(diff_of(Some((true, 0, 1)), f(1, 1)), Some(Diff::Only));
        let d = std::env::temp_dir().join(format!("exr-cmp-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a"), vec![1u8; 3 << 20]).unwrap();
        std::fs::write(d.join("b"), vec![1u8; 3 << 20]).unwrap();
        let mut x = vec![1u8; 3 << 20];
        x[(3 << 20) - 1] = 2;
        std::fs::write(d.join("c"), x).unwrap();
        assert!(same_content(&d.join("a"), &d.join("b")));
        assert!(!same_content(&d.join("a"), &d.join("c")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
