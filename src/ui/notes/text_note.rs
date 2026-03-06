use eframe::egui;

use crate::ui::atoms::crt_multiline_input;

pub fn render_text_note(content: &mut String, ui: &mut egui::Ui) -> bool {
    ui.add(crt_multiline_input(content, 3)).changed()
}
