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
                    title: None,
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
                    title: None,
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
                    title: None,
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
                        // Header: title (double-click to edit) + delete button
                        let editing_key = egui::Id::new(("editing_title", i));
                        let editing = ui
                            .data(|d| d.get_temp::<bool>(editing_key))
                            .unwrap_or(false);

                        ui.horizontal(|ui| {
                            let display_title = note
                                .title
                                .clone()
                                .unwrap_or_else(|| {
                                    format!("#{} {}", i + 1, note.kind.label())
                                });

                            if editing {
                                let mut title_buf = note
                                    .title
                                    .clone()
                                    .unwrap_or_default();
                                let te_id = egui::Id::new(("title_edit", i));
                                let response = ui.add(
                                    egui::TextEdit::singleline(&mut title_buf)
                                        .id(te_id)
                                        .desired_width(ui.available_width() - 40.0)
                                        .font(egui::TextStyle::Small)
                                        .text_color(CRT_GREEN),
                                );
                                if response.changed() {
                                    note.title = Some(title_buf);
                                    save_needed = true;
                                }
                                if response.lost_focus() {
                                    ui.data_mut(|d| {
                                        d.insert_temp(editing_key, false);
                                    });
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
                                    });
                                    let te_id = egui::Id::new(("title_edit", i));
                                    ui.ctx()
                                        .memory_mut(|mem| mem.request_focus(te_id));
                                }
                            }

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
                                let mut insert_after: Option<usize> = None;
                                let unchecked_count =
                                    items.iter().filter(|it| !it.checked).count();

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
                                            let te_id =
                                                egui::Id::new(("check_item", i, j));
                                            let response = ui.add(
                                                egui::TextEdit::singleline(&mut item.text)
                                                    .id(te_id)
                                                    .desired_width(remaining.max(40.0))
                                                    .text_color(CRT_GREEN),
                                            );
                                            if response.changed() {
                                                save_needed = true;
                                            }
                                            if response.lost_focus()
                                                && ui.input(|inp| {
                                                    inp.key_pressed(egui::Key::Enter)
                                                })
                                            {
                                                insert_after = Some(j);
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
                                } else if let Some(idx) = insert_after {
                                    items.insert(idx + 1, CheckItem {
                                        text: String::new(),
                                        checked: false,
                                    });
                                    save_needed = true;
                                    let new_id =
                                        egui::Id::new(("check_item", i, idx + 1));
                                    ui.ctx()
                                        .memory_mut(|mem| mem.request_focus(new_id));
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
                                    // Focus the new item on next frame
                                    let new_id =
                                        egui::Id::new(("check_item", i, unchecked_count));
                                    ui.ctx().memory_mut(|mem| mem.request_focus(new_id));
                                }
                            }
                            NoteKind::Bullets { items } => {
                                let mut items_to_remove = Vec::new();
                                let mut insert_after: Option<usize> = None;

                                for (j, item) in items.iter_mut().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new("•")
                                                .size(14.0)
                                                .color(CRT_GREEN),
                                        );
                                        let remaining = ui.available_width() - 25.0;
                                        let te_id =
                                            egui::Id::new(("bullet_item", i, j));
                                        let response = ui.add(
                                            egui::TextEdit::singleline(item)
                                                .id(te_id)
                                                .desired_width(remaining.max(40.0))
                                                .text_color(CRT_GREEN),
                                        );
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
                                } else if let Some(idx) = insert_after {
                                    items.insert(idx + 1, String::new());
                                    save_needed = true;
                                    let new_id =
                                        egui::Id::new(("bullet_item", i, idx + 1));
                                    ui.ctx()
                                        .memory_mut(|mem| mem.request_focus(new_id));
                                }

                                if ui
                                    .button(egui::RichText::new("[ + ]").size(10.0).color(CRT_GREEN))
                                    .clicked()
                                {
                                    items.push(String::new());
                                    save_needed = true;
                                    let new_id =
                                        egui::Id::new(("bullet_item", i, items.len() - 1));
                                    ui.ctx()
                                        .memory_mut(|mem| mem.request_focus(new_id));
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
