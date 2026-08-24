use crate::models::note::{cascade_grid_pos, NotesData};
use std::path::PathBuf;

fn notes_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("vantomic_notes.json")
}

/// Pure legacy-file migration: assigns ids to id==0 notes (sequential from
/// max(existing nonzero ids)+1), clamps `next_id` up to max(all ids)+1, and
/// gives pos-less notes cascade grid slots. Returns true if anything changed.
pub fn migrate(data: &mut NotesData) -> bool {
    let mut changed = false;

    let mut next = data
        .notes
        .iter()
        .map(|n| n.id)
        .filter(|&id| id != 0)
        .max()
        .unwrap_or(0)
        + 1;
    for note in &mut data.notes {
        if note.id == 0 {
            note.id = next;
            next += 1;
            changed = true;
        }
    }

    // Clamp next_id to max(all ids)+1 (idempotent for migrated files).
    if data.next_id < next {
        data.next_id = next;
        changed = true;
    }

    for (i, note) in data.notes.iter_mut().enumerate() {
        if note.pos.is_none() {
            note.pos = Some(cascade_grid_pos(i % 4, i / 4));
            changed = true;
        }
    }

    changed
}

pub fn load_notes() -> NotesData {
    let mut data = std::fs::read_to_string(notes_path())
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default();

    // Durable migration: persist immediately so a crash after first run of the
    // new version doesn't re-stack windows on every launch.
    if migrate(&mut data) {
        save_notes(&data);
    }
    data
}

pub fn save_notes(data: &NotesData) {
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = std::fs::write(notes_path(), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::note::{NoteKind, StickyNote};

    fn text_note(content: &str) -> StickyNote {
        StickyNote {
            kind: NoteKind::Text {
                content: content.to_string(),
            },
            title: None,
            id: 0,
            pos: None,
            size: None,
            visible: true,
        }
    }

    #[test]
    fn legacy_json_without_v2_fields_parses_and_migrates() {
        let legacy = r#"{"notes":[{"kind":{"Text":{"content":"hi"}}}]}"#;
        let mut data: NotesData = serde_json::from_str(legacy).unwrap();
        assert_eq!(data.notes.len(), 1);
        assert_eq!(data.notes[0].id, 0);
        assert!(data.notes[0].pos.is_none());

        assert!(migrate(&mut data));
        assert_eq!(data.notes[0].id, 1);
        assert_eq!(data.next_id, 2);
        assert_eq!(data.notes[0].pos, Some([40.0, 60.0]));
    }

    #[test]
    fn three_legacy_notes_get_distinct_ids_and_positions() {
        let mut data = NotesData {
            notes: vec![text_note("a"), text_note("b"), text_note("c")],
            next_id: 0,
        };
        assert!(migrate(&mut data));

        let ids: Vec<u64> = data.notes.iter().map(|n| n.id).collect();
        assert_eq!(ids, vec![1, 2, 3]);
        assert_eq!(data.next_id, 4);

        let positions: Vec<[f32; 2]> = data.notes.iter().map(|n| n.pos.unwrap()).collect();
        for (i, p) in positions.iter().enumerate() {
            for q in &positions[i + 1..] {
                assert_ne!(p, q);
            }
        }
        assert_eq!(positions[0], [40.0, 60.0]);
        assert_eq!(positions[1], [40.0 + 220.0, 60.0]);
    }

    #[test]
    fn migrated_file_roundtrip_is_idempotent() {
        let data = NotesData {
            notes: vec![
                StickyNote { kind: NoteKind::Bullets { items: vec![] }, title: Some("t".into()), id: 7, pos: Some([120.0, 80.0]), size: Some([300.0, 200.0]), visible: true },
                StickyNote { kind: NoteKind::Text { content: "x".into() }, title: None, id: 9, pos: Some([10.0, 10.0]), size: None, visible: true },
            ],
            next_id: 12,
        };
        let json = serde_json::to_string(&data).unwrap();
        let mut reloaded: NotesData = serde_json::from_str(&json).unwrap();
        assert!(!migrate(&mut reloaded));
        assert_eq!(reloaded.notes[0].id, 7);
        assert_eq!(reloaded.notes[0].pos, Some([120.0, 80.0]));
        assert_eq!(reloaded.notes[0].size, Some([300.0, 200.0]));
        assert_eq!(reloaded.next_id, 12);
    }

    #[test]
    fn next_id_clamped_up_for_hand_edited_files() {
        let mut data = NotesData {
            notes: vec![StickyNote { kind: NoteKind::Text { content: "x".into() }, title: None, id: 5, pos: Some([1.0, 1.0]), size: None, visible: true }],
            next_id: 2,
        };
        assert!(migrate(&mut data));
        assert_eq!(data.next_id, 6);
    }
}
