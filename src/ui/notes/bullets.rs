use eframe::egui;

use crate::theme::CRT_GREEN;
use crate::ui::atoms::{crt_button, crt_delete_button, crt_text_input};

pub fn render_bullets(items: &mut Vec<String>, note_index: usize, ui: &mut egui::Ui) -> bool {
    let mut save_needed = false;
    let mut items_to_remove = Vec::new();
    let mut insert_after: Option<usize> = None;

    let focus_key = egui::Id::new(("bullet_focus", note_index));
    let pending_focus: Option<usize> = ui.data(|d| d.get_temp(focus_key));

    for (j, item) in items.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("•").size(14.0).color(CRT_GREEN));
            let remaining = ui.available_width() - 25.0;
            let response = ui.add(crt_text_input(item, remaining.max(40.0)));
            if pending_focus == Some(j) {
                response.request_focus();
            }
            if response.changed() {
                save_needed = true;
            }
            if response.lost_focus()
                && ui.input(|inp| inp.key_pressed(egui::Key::Enter))
            {
                insert_after = Some(j);
            }
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    if crt_delete_button(ui, 10.0).clicked() {
                        items_to_remove.push(j);
                    }
                },
            );
        });
    }

    if pending_focus.is_some() {
        ui.data_mut(|d| d.insert_temp(focus_key, usize::MAX));
    }

    if !items_to_remove.is_empty() {
        for &idx in items_to_remove.iter().rev() {
            items.remove(idx);
        }
        save_needed = true;
    } else if let Some(idx) = insert_after {
        items.insert(idx + 1, String::new());
        save_needed = true;
        ui.data_mut(|d| d.insert_temp(focus_key, idx + 1));
    }

    if crt_button(ui, "[ + ]", 10.0).clicked() {
        items.push(String::new());
        save_needed = true;
        ui.data_mut(|d| d.insert_temp(focus_key, items.len() - 1));
    }

    save_needed
}
