use eframe::egui;

use crate::app::SharedNotes;
use crate::models::note::{CheckItem, NoteKind, StickyNote};
use crate::ui::atoms::crt_button;

/// Sanity cap on concurrent notes; creation is refused above this.
pub const MAX_NOTES: usize = 64;

fn push_new_note(shared: &SharedNotes, kind: NoteKind) {
    let mut sh = shared.lock().unwrap();
    if sh.data.notes.len() >= MAX_NOTES {
        return;
    }
    let id = sh.data.alloc_note_id();
    sh.data.notes.push(StickyNote {
        kind,
        title: None,
        id,
        pos: None,
        size: None,
        visible: true,
    });
}

pub fn render_note_toolbar(shared: &SharedNotes, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let at_cap = {
            let sh = shared.lock().unwrap();
            sh.data.notes.len() >= MAX_NOTES
        };

        if crt_button(ui, "[ + TEXT ]", 14.0).clicked() && !at_cap {
            push_new_note(
                shared,
                NoteKind::Text {
                    content: String::new(),
                },
            );
        }

        if crt_button(ui, "[ + CHECK ]", 14.0).clicked() && !at_cap {
            push_new_note(
                shared,
                NoteKind::Checklist {
                    items: vec![CheckItem {
                        text: String::new(),
                        checked: false,
                    }],
                },
            );
        }

        if crt_button(ui, "[ + BULLETS ]", 14.0).clicked() && !at_cap {
            push_new_note(
                shared,
                NoteKind::Bullets {
                    items: vec![String::new()],
                },
            );
        }
    });
}
