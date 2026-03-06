use eframe::egui;

use crate::models::note::{CheckItem, NoteKind, NotesData, StickyNote};
use crate::persistence::notes::save_notes;
use crate::theme::{CRT_DARK_GREEN, CRT_DIM_GREEN, CRT_GREEN};

pub fn render_notes(notes: &mut NotesData, note_to_delete: &mut Option<usize>, ui: &mut egui::Ui) {
    ui.vertical(|ui| {
        ui.label(
            egui::RichText::new("── STICKY NOTES ──")
                .size(16.0)
                .color(CRT_DARK_GREEN),
        );

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui
                .button(egui::RichText::new("[ + TEXT ]").color(CRT_GREEN))
                .clicked()
            {
                notes.notes.push(StickyNote {
                    kind: NoteKind::Text {
                        content: String::new(),
                    },
                });
                save_notes(notes);
            }

            if ui
                .button(egui::RichText::new("[ + CHECK ]").color(CRT_GREEN))
                .clicked()
            {
                notes.notes.push(StickyNote {
                    kind: NoteKind::Checklist {
                        items: vec![CheckItem {
                            text: String::new(),
                            checked: false,
                        }],
                    },
                });
                save_notes(notes);
            }

            if ui
                .button(egui::RichText::new("[ + BULLETS ]").color(CRT_GREEN))
                .clicked()
            {
                notes.notes.push(StickyNote {
                    kind: NoteKind::Bullets {
                        items: vec![String::new()],
                    },
                });
                save_notes(notes);
            }
        });

        ui.add_space(8.0);

        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let mut save_needed = false;

                for (i, note) in notes.notes.iter_mut().enumerate() {
                    ui.group(|ui| {
                        // Header: #N TYPE + delete button
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "#{} {}",
                                    i + 1,
                                    note.kind.label()
                                ))
                                .size(12.0)
                                .color(CRT_DARK_GREEN),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .button(
                                            egui::RichText::new("[x]")
                                                .size(12.0)
                                                .color(egui::Color32::from_rgb(180, 0, 0)),
                                        )
                                        .clicked()
                                    {
                                        *note_to_delete = Some(i);
                                    }
                                },
                            );
                        });

                        // Note body depends on kind
                        match &mut note.kind {
                            NoteKind::Text { content } => {
                                let response = ui.add(
                                    egui::TextEdit::multiline(content)
                                        .desired_width(f32::INFINITY)
                                        .desired_rows(3)
                                        .text_color(CRT_GREEN),
                                );
                                if response.changed() {
                                    save_needed = true;
                                }
                            }
                            NoteKind::Checklist { items } => {
                                // Sort: unchecked first, checked last
                                items.sort_by_key(|item| item.checked);

                                let mut items_to_remove = Vec::new();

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
                                            let response = ui.add(
                                                egui::TextEdit::singleline(&mut item.text)
                                                    .desired_width(remaining.max(40.0))
                                                    .text_color(CRT_GREEN),
                                            );
                                            if response.changed() {
                                                save_needed = true;
                                            }
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .button(
                                                        egui::RichText::new("[x]")
                                                            .size(10.0)
                                                            .color(egui::Color32::from_rgb(180, 0, 0)),
                                                    )
                                                    .clicked()
                                                {
                                                    items_to_remove.push(j);
                                                }
                                            },
                                        );
                                    });
                                }

                                if !items_to_remove.is_empty() {
                                    for &idx in items_to_remove.iter().rev() {
                                        items.remove(idx);
                                    }
                                    save_needed = true;
                                }

                                if ui
                                    .button(egui::RichText::new("[ + ]").size(10.0).color(CRT_GREEN))
                                    .clicked()
                                {
                                    items.push(CheckItem {
                                        text: String::new(),
                                        checked: false,
                                    });
                                    save_needed = true;
                                }
                            }
                            NoteKind::Bullets { items } => {
                                let mut items_to_remove = Vec::new();

                                for (j, item) in items.iter_mut().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new("•")
                                                .size(14.0)
                                                .color(CRT_GREEN),
                                        );
                                        let remaining = ui.available_width() - 25.0;
                                        let response = ui.add(
                                            egui::TextEdit::singleline(item)
                                                .desired_width(remaining.max(40.0))
                                                .text_color(CRT_GREEN),
                                        );
                                        if response.changed() {
                                            save_needed = true;
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .button(
                                                        egui::RichText::new("[x]")
                                                            .size(10.0)
                                                            .color(egui::Color32::from_rgb(180, 0, 0)),
                                                    )
                                                    .clicked()
                                                {
                                                    items_to_remove.push(j);
                                                }
                                            },
                                        );
                                    });
                                }

                                if !items_to_remove.is_empty() {
                                    for &idx in items_to_remove.iter().rev() {
                                        items.remove(idx);
                                    }
                                    save_needed = true;
                                }

                                if ui
                                    .button(egui::RichText::new("[ + ]").size(10.0).color(CRT_GREEN))
                                    .clicked()
                                {
                                    items.push(String::new());
                                    save_needed = true;
                                }
                            }
                        }
                    });
                    ui.add_space(4.0);
                }

                if save_needed {
                    save_notes(notes);
                }
            });
    });
}
