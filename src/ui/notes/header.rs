use eframe::egui;

use crate::models::note::{CheckItem, NoteKind, NotesData, StickyNote};
use crate::persistence::notes::save_notes;
use crate::ui::atoms::crt_button;

pub fn render_header(notes: &mut NotesData, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if crt_button(ui, "[ + TEXT ]", 14.0).clicked() {
            notes.notes.push(StickyNote {
                kind: NoteKind::Text {
                    content: String::new(),
                },
                title: None,
            });
            save_notes(notes);
        }

        if crt_button(ui, "[ + CHECK ]", 14.0).clicked() {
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

        if crt_button(ui, "[ + BULLETS ]", 14.0).clicked() {
            notes.notes.push(StickyNote {
                kind: NoteKind::Bullets {
                    items: vec![String::new()],
                },
                title: None,
            });
            save_notes(notes);
        }
    });
}
