//! Centro de operaciones: tarjetas abajo a la derecha con lo que se está copiando o moviendo,
//! su progreso, velocidad y tiempo restante, con pausa, cancelar y las preguntas de «ya existe».

use std::sync::atomic::Ordering;
use std::time::Duration;

use egui::{self, Align, Align2, Color32, CornerRadius, Layout, RichText, Stroke, vec2};

use super::ui::{body, semibold};
use super::undo::UndoOp;
use super::{Action, ExplorerApp};
use crate::core::format;
use crate::ops::{Conflict, Kind, State};

impl ExplorerApp {
    /// Lo que acaba de terminar: deshacer, aviso y selección.
    pub(super) fn ops_poll(&mut self) {
        for j in self.ops.jobs() {
            let st = j.state();
            if !st.finished() || self.ops_seen.contains(&j.id) {
                continue;
            }
            self.ops_seen.insert(j.id);
            let pairs = j.pairs.lock().unwrap().clone();
            // Al sincronizar se reemplaza: deshacer no podría devolver lo que había.
            if !pairs.is_empty() && j.targets.is_empty() {
                let op = if j.kind == Kind::Move { UndoOp::Moved(pairs) } else { UndoOp::Copied(pairs) };
                self.select_after(&op.result_paths(true));
                self.record(op);
            }
            let verb = if !j.targets.is_empty() { "Sincronizado" } else if j.kind == Kind::Move { "Movido" } else { "Copiado" };
            match st {
                State::Done => self.notify(format!("{verb}: {}", format::count(j.done_files.load(Ordering::Relaxed), "archivo", "archivos")), false),
                State::Cancelled => self.notify("Operación cancelada", false),
                State::Failed(e) => self.notify(e, true),
                _ => {}
            }
        }
        // Las terminadas desaparecen solas al rato.
        let old = self.ops.jobs().iter().any(|j| j.state().finished() && j.finished_at.lock().unwrap().is_some_and(|t| t.elapsed() > Duration::from_secs(6)));
        if old && !self.ops.jobs().iter().any(|j| matches!(j.state(), State::Failed(_))) {
            self.ops.clear_finished();
        }
    }

    pub(super) fn ops_panel(&mut self, ctx: &egui::Context, _actions: &mut Vec<Action>) {
        let jobs = self.ops.jobs();
        if jobs.is_empty() {
            return;
        }
        let pal = self.pal.clone();
        let active = jobs.iter().any(|j| !j.state().finished());
        if active {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        // Una pregunta pendiente siempre se ve.
        if jobs.iter().any(|j| matches!(j.state(), State::Asking(_))) {
            self.ops_open = true;
        }
        let mut toggle = false;
        egui::Area::new(egui::Id::unique("operaciones"))
            .anchor(Align2::RIGHT_BOTTOM, vec2(-14.0, -40.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(pal.toolbar)
                    .stroke(Stroke::new(1.0, pal.sep))
                    .corner_radius(CornerRadius::same(10))
                    .shadow(egui::Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_black_alpha(40) })
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(330.0);
                        ui.horizontal(|ui| {
                            let n = jobs.iter().filter(|j| !j.state().finished()).count();
                            let title = if n == 0 { "Operaciones terminadas".to_string() } else { format::count(n as u64, "operación en curso", "operaciones en curso") };
                            ui.label(RichText::new(title).font(semibold(12.0)).color(pal.text));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button(if self.ops_open { "▾" } else { "▴" }).clicked() {
                                    toggle = true;
                                }
                                if !active && ui.small_button("Limpiar").clicked() {
                                    self.ops.clear_finished();
                                }
                            });
                        });
                        if !self.ops_open {
                            // Plegado: una sola barra con el total.
                            let (d, t) = jobs.iter().filter(|j| !j.state().finished()).fold((0u64, 0u64), |a, j| (a.0 + j.done_bytes.load(Ordering::Relaxed), a.1 + j.total_bytes.load(Ordering::Relaxed)));
                            if t > 0 {
                                ui.add(egui::ProgressBar::new(d as f32 / t as f32).desired_height(5.0));
                            }
                            return;
                        }
                        for j in jobs.iter().rev().take(5) {
                            ui.add_space(6.0);
                            job_card(ui, &pal, j);
                        }
                    });
            });
        if toggle {
            self.ops_open = !self.ops_open;
        }
    }
}

fn job_card(ui: &mut egui::Ui, pal: &super::ui::Palette, j: &crate::ops::Job) {
    let st = j.state();
    let dest = j.dest.file_name().map_or_else(|| j.dest.display().to_string(), |n| n.to_string_lossy().into_owned());
    let what = if j.sources.len() == 1 {
        format!("«{}»", j.sources[0].file_name().unwrap_or_default().to_string_lossy())
    } else {
        format::count(j.sources.len() as u64, "elemento", "elementos")
    };
    let verb = match (j.kind, st.finished()) {
        (Kind::Copy, false) => "Copiando",
        (Kind::Move, false) => "Moviendo",
        (Kind::Copy, true) => "Copiado",
        (Kind::Move, true) => "Movido",
    };
    ui.separator();
    ui.add(egui::Label::new(RichText::new(format!("{verb} {what} a «{dest}»")).font(body(12.0)).color(pal.text)).truncate());
    let (done, total) = (j.done_bytes.load(Ordering::Relaxed), j.total_bytes.load(Ordering::Relaxed));
    let frac = if total > 0 { done as f32 / total as f32 } else if st.finished() { 1.0 } else { 0.0 };
    ui.add(egui::ProgressBar::new(frac).desired_height(5.0).fill(match st {
        State::Failed(_) => pal.red,
        State::Done => Color32::from_rgb(52, 199, 89),
        _ => pal.accent,
    }));
    let paused = j.paused.load(Ordering::Relaxed);
    let line = match &st {
        State::Queued => "En cola".to_string(),
        State::Counting => "Contando archivos…".to_string(),
        State::Asking(_) => "Esperando tu respuesta".to_string(),
        State::Done => format!("{} en {}", format::size_human(total), j.finished_at.lock().unwrap().zip(*j.started.lock().unwrap()).map(|(a, b)| format::duration(a - b)).unwrap_or_default()),
        State::Cancelled => "Cancelada".to_string(),
        State::Failed(e) => e.clone(),
        State::Running if paused => format!("En pausa · {} de {}", format::size_human(done), format::size_human(total)),
        State::Running => {
            let mut s = format!("{} de {}", format::size_human(done), format::size_human(total));
            let sp = j.speed();
            if sp > 0.0 {
                s.push_str(&format!(" · {}/s", format::size_human(sp as u64)));
            }
            if let Some(r) = j.remaining().filter(|r| r.as_secs() >= 2) {
                s.push_str(&format!(" · quedan {}", format::duration(r)));
            }
            s
        }
    };
    ui.horizontal(|ui| {
        let color = if matches!(st, State::Failed(_)) { pal.red } else { pal.text2 };
        ui.add(egui::Label::new(RichText::new(line).font(body(11.0)).color(color)).truncate());
        if !st.finished() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("✕").on_hover_text("Cancelar").clicked() {
                    j.cancel();
                }
                if matches!(st, State::Running) && ui.small_button(if paused { "▶" } else { "⏸" }).on_hover_text(if paused { "Seguir" } else { "Pausa" }).clicked() {
                    j.pause(!paused);
                }
            });
        }
    });
    if matches!(st, State::Running) && !paused {
        let cur = j.current.lock().unwrap().clone();
        if !cur.is_empty() {
            ui.add(egui::Label::new(RichText::new(cur).font(body(10.5)).color(pal.text3)).truncate());
        }
    }
    if let State::Asking(p) = &st {
        ui.add_space(2.0);
        ui.label(RichText::new(format!("Ya existe «{}» en el destino.", p.file_name().unwrap_or_default().to_string_lossy())).font(body(11.5)).color(pal.text));
        let id = egui::Id::unique(("para todos", j.id));
        let mut all = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        ui.horizontal(|ui| {
            if ui.button("Reemplazar").clicked() {
                j.answer(Conflict::Replace, all);
            }
            if ui.button("Saltar").clicked() {
                j.answer(Conflict::Skip, all);
            }
            if ui.button("Conservar ambos").clicked() {
                j.answer(Conflict::KeepBoth, all);
            }
        });
        if ui.checkbox(&mut all, "Hacer lo mismo con los demás").changed() {
            ui.data_mut(|d| d.insert_temp(id, all));
        }
    }
}
