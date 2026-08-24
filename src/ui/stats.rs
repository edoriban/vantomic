use eframe::egui;

use crate::app::SharedPomodoro;
use crate::theme::{CRT_DIM_GREEN, CRT_GREEN};
use crate::ui::atoms::{crt_button, crt_button_dim, crt_heading};

/// Stats view: completed-today count from already-loaded DailyStats data.
pub fn render_stats(completed_today: u32, ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(24.0);
        crt_heading(ui, "COMPLETED TODAY", 14.0, CRT_DIM_GREEN);
        ui.add_space(8.0);
        crt_heading(ui, &completed_today.to_string(), 48.0, CRT_GREEN);
    });
}

/// Compact timer transport for the root Stats view: phase + time readout with
/// start/pause and reset, operating on the shared pomodoro state so the user
/// can drive the timer without opening the widget. Tiny locks: readout and
/// each action take their own guard.
pub fn render_transport(shared_pomo: &SharedPomodoro, ui: &mut egui::Ui) {
    let (readout, start_label) = {
        let ps = shared_pomo.lock().unwrap();
        (
            format!("{} · {}", ps.pomo.phase_label(), ps.pomo.formatted_time()),
            if ps.pomo.running {
                "[ PAUSE ]"
            } else {
                "[ START ]"
            },
        )
    };

    ui.vertical_centered(|ui| {
        crt_heading(ui, &readout, 14.0, CRT_GREEN);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if crt_button(ui, start_label, 13.0).clicked() {
                shared_pomo.lock().unwrap().pomo.start_pause();
            }
            ui.add_space(6.0);
            if crt_button_dim(ui, "[ RESET ]", 13.0).clicked() {
                shared_pomo.lock().unwrap().pomo.reset();
            }
        });
    });
}
