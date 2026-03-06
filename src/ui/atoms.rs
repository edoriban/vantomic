use eframe::egui;

use crate::theme::{CRT_DIM_GREEN, CRT_GREEN, CRT_WARN_GREEN};

pub fn crt_button(ui: &mut egui::Ui, label: &str, size: f32) -> egui::Response {
    ui.button(egui::RichText::new(label).size(size).color(CRT_GREEN))
}

pub fn crt_button_dim(ui: &mut egui::Ui, label: &str, size: f32) -> egui::Response {
    ui.button(egui::RichText::new(label).size(size).color(CRT_DIM_GREEN))
}

pub fn crt_delete_button(ui: &mut egui::Ui, size: f32) -> egui::Response {
    ui.button(egui::RichText::new("[x]").size(size).color(CRT_WARN_GREEN))
}

pub fn crt_text_input(text: &mut String, width: f32) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text)
        .desired_width(width)
        .text_color(CRT_GREEN)
}

pub fn crt_text_input_small(text: &mut String, width: f32) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text)
        .desired_width(width)
        .font(egui::TextStyle::Small)
        .text_color(CRT_GREEN)
}

pub fn crt_multiline_input(text: &mut String, rows: usize) -> egui::TextEdit<'_> {
    egui::TextEdit::multiline(text)
        .desired_width(f32::INFINITY)
        .desired_rows(rows)
        .text_color(CRT_GREEN)
}

pub fn crt_heading(ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32) {
    ui.label(egui::RichText::new(text).size(size).color(color));
}
