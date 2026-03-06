use eframe::egui;

use crate::models::pomodoro::Pomodoro;
use crate::theme::{CRT_DARK_GREEN, CRT_DIM_GREEN, CRT_GREEN};

pub fn render_pomodoro(pomodoro: &mut Pomodoro, ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(20.0);

        ui.label(
            egui::RichText::new(pomodoro.phase_label())
                .size(24.0)
                .color(CRT_DIM_GREEN),
        );

        ui.add_space(10.0);

        ui.label(
            egui::RichText::new(pomodoro.formatted_time())
                .size(72.0)
                .color(CRT_GREEN),
        );

        ui.add_space(20.0);

        ui.horizontal(|ui| {
            ui.add_space(ui.available_width() / 2.0 - 100.0);

            let start_label = if pomodoro.running {
                "[ PAUSE ]"
            } else {
                "[ START ]"
            };
            if ui
                .button(egui::RichText::new(start_label).size(18.0).color(CRT_GREEN))
                .clicked()
            {
                pomodoro.start_pause();
            }

            ui.add_space(10.0);

            if ui
                .button(
                    egui::RichText::new("[ RESET ]")
                        .size(18.0)
                        .color(CRT_DIM_GREEN),
                )
                .clicked()
            {
                pomodoro.reset();
            }
        });

        ui.add_space(10.0);

        let progress = 1.0 - (pomodoro.remaining_secs as f32 / pomodoro.total_secs() as f32);
        let bar_width = ui.available_width() * 0.8;
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(bar_width, 8.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, 2.0, CRT_DARK_GREEN);
        let mut filled = rect;
        filled.set_width(rect.width() * progress);
        painter.rect_filled(filled, 2.0, CRT_GREEN);
    });
}
