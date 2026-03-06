use eframe::egui;

use crate::models::note::CheckItem;
use crate::theme::CRT_DIM_GREEN;
use crate::ui::atoms::{crt_button, crt_delete_button, crt_text_input};

pub fn render_checklist(items: &mut Vec<CheckItem>, note_index: usize, ui: &mut egui::Ui) -> bool {
    let mut save_needed = false;
    let mut items_to_remove = Vec::new();
    let mut insert_after: Option<usize> = None;
    let unchecked_count = items.iter().filter(|it| !it.checked).count();

    let focus_key = egui::Id::new(("check_focus", note_index));
    let pending_focus: Option<usize> = ui.data(|d| d.get_temp(focus_key));

    for (j, item) in items.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            if ui.checkbox(&mut item.checked, "").changed() {
                save_needed = true;
            }
            if item.checked {
                ui.label(
                    egui::RichText::new(&item.text)
                        .strikethrough()
                        .color(CRT_DIM_GREEN),
                );
            } else {
                let remaining = ui.available_width() - 25.0;
                let response = ui.add(crt_text_input(&mut item.text, remaining.max(40.0)));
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
        items.insert(
            idx + 1,
            CheckItem {
                text: String::new(),
                checked: false,
            },
        );
        save_needed = true;
        ui.data_mut(|d| d.insert_temp(focus_key, idx + 1));
    }

    if crt_button(ui, "[ + ]", 10.0).clicked() {
        items.push(CheckItem {
            text: String::new(),
            checked: false,
        });
        save_needed = true;
        ui.data_mut(|d| d.insert_temp(focus_key, unchecked_count));
    }

    save_needed
}
