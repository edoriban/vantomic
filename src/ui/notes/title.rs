use eframe::egui;

use crate::models::note::StickyNote;
use crate::theme::CRT_DARK_GREEN;
use crate::ui::atoms::{crt_delete_button, crt_text_input_small};

pub fn render_title(
    note: &mut StickyNote,
    index: usize,
    note_to_delete: &mut Option<usize>,
    ui: &mut egui::Ui,
) -> bool {
    let mut save_needed = false;

    let editing_key = egui::Id::new(("editing_title", index));
    let editing = ui
        .data(|d| d.get_temp::<bool>(editing_key))
        .unwrap_or(false);
    let title_focus_key = egui::Id::new(("title_focus", index));
    let want_title_focus = ui
        .data(|d| d.get_temp::<bool>(title_focus_key))
        .unwrap_or(false);

    ui.horizontal(|ui| {
        let display_title = note
            .title
            .clone()
            .unwrap_or_else(|| format!("#{} {}", index + 1, note.kind.label()));

        if editing {
            let mut title_buf = note.title.clone().unwrap_or_default();
            let response = ui.add(crt_text_input_small(
                &mut title_buf,
                ui.available_width() - 40.0,
            ));
            if want_title_focus {
                response.request_focus();
                ui.data_mut(|d| d.insert_temp(title_focus_key, false));
            }
            if response.changed() {
                note.title = Some(title_buf);
                save_needed = true;
            }
            if response.lost_focus() {
                ui.data_mut(|d| d.insert_temp(editing_key, false));
            }
        } else {
            let label = ui.label(
                egui::RichText::new(&display_title)
                    .size(12.0)
                    .color(CRT_DARK_GREEN),
            );
            if label.double_clicked() {
                if note.title.is_none() {
                    note.title = Some(display_title);
                    save_needed = true;
                }
                ui.data_mut(|d| {
                    d.insert_temp(editing_key, true);
                    d.insert_temp(title_focus_key, true);
                });
            }
        }

        ui.with_layout(
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                if crt_delete_button(ui, 12.0).clicked() {
                    *note_to_delete = Some(index);
                }
            },
        );
    });

    save_needed
}
