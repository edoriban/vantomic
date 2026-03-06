use eframe::egui;

use crate::models::note::NotesData;
use crate::models::pomodoro::Pomodoro;
use crate::persistence::notes::save_notes;
use crate::theme;
use crate::ui;

pub struct VantomicApp {
    pomodoro: Pomodoro,
    notes: NotesData,
    note_to_delete: Option<usize>,
}

impl Default for VantomicApp {
    fn default() -> Self {
        Self {
            pomodoro: Pomodoro::default(),
            notes: crate::persistence::notes::load_notes(),
            note_to_delete: None,
        }
    }
}

impl eframe::App for VantomicApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::apply_crt_style(ctx);

        self.pomodoro.tick();

        if self.pomodoro.running {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            let panel_rect = ui.max_rect();

            ui.columns(2, |columns| {
                columns[0].vertical(|ui| {
                    ui::pomodoro::render_pomodoro(&mut self.pomodoro, ui);
                });

                columns[1].vertical(|ui| {
                    ui::notes::render_notes(&mut self.notes, &mut self.note_to_delete, ui);
                });
            });

            let painter = ui.painter();
            theme::draw_scanlines(painter, panel_rect);
        });

        if let Some(idx) = self.note_to_delete.take() {
            if idx < self.notes.notes.len() {
                self.notes.notes.remove(idx);
                save_notes(&self.notes);
            }
        }
    }
}
