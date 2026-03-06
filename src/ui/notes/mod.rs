mod bullets;
mod checklist;
mod header;
mod text_note;
mod title;

use eframe::egui;

use crate::models::note::{NoteKind, NotesData};
use crate::persistence::notes::save_notes;
use crate::theme::CRT_DARK_GREEN;
use crate::ui::atoms::crt_heading;

pub fn render_notes(notes: &mut NotesData, note_to_delete: &mut Option<usize>, ui: &mut egui::Ui) {
    ui.vertical(|ui| {
        crt_heading(ui, "── STICKY NOTES ──", 16.0, CRT_DARK_GREEN);
        ui.add_space(8.0);

        header::render_header(notes, ui);
        ui.add_space(8.0);

        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let mut save_needed = false;

                for (i, note) in notes.notes.iter_mut().enumerate() {
                    ui.group(|ui| {
                        save_needed |= title::render_title(note, i, note_to_delete, ui);

                        note.kind.sort_checklist();

                        match &mut note.kind {
                            NoteKind::Text { content } => {
                                save_needed |= text_note::render_text_note(content, ui);
                            }
                            NoteKind::Checklist { items } => {
                                save_needed |= checklist::render_checklist(items, i, ui);
                            }
                            NoteKind::Bullets { items } => {
                                save_needed |= bullets::render_bullets(items, i, ui);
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
