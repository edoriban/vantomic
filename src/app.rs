use eframe::egui;

use crate::models::note::NotesData;
use crate::models::pomodoro::{Pomodoro, TickResult};
use crate::notifications;
use crate::persistence::notes::save_notes;
use crate::persistence::stats::{self, DailyStats};
use crate::theme;
use crate::ui;

pub struct VantomicApp {
    pomodoro: Pomodoro,
    notes: NotesData,
    note_to_delete: Option<usize>,
    stats: DailyStats,
}

impl Default for VantomicApp {
    fn default() -> Self {
        Self {
            pomodoro: Pomodoro::default(),
            notes: crate::persistence::notes::load_notes(),
            note_to_delete: None,
            stats: stats::load_stats(),
        }
    }
}

impl eframe::App for VantomicApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::apply_crt_style(ctx);

        let tick_result = self.pomodoro.tick();
        match tick_result {
            TickResult::WorkCompleted => {
                let today = chrono::Local::now().format("%Y-%m-%d").to_string();
                if self.stats.date != today {
                    self.stats.date = today;
                    self.stats.completed = 0;
                }
                self.stats.completed += 1;
                stats::save_stats(&self.stats);
                notifications::notify_work_complete();
            }
            TickResult::BreakCompleted => {
                notifications::notify_break_complete();
            }
            _ => {}
        }

        if self.pomodoro.running {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            let panel_rect = ui.max_rect();

            ui.columns(2, |columns| {
                columns[0].vertical(|ui| {
                    ui::pomodoro::render_pomodoro(
                        &mut self.pomodoro,
                        self.stats.completed,
                        ui,
                    );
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
