use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct CheckItem {
    pub text: String,
    pub checked: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum NoteKind {
    Text { content: String },
    Checklist { items: Vec<CheckItem> },
    Bullets { items: Vec<String> },
}

impl NoteKind {
    pub fn label(&self) -> &str {
        match self {
            Self::Text { .. } => "TEXT",
            Self::Checklist { .. } => "CHECK",
            Self::Bullets { .. } => "BULLETS",
        }
    }

    pub fn sort_checklist(&mut self) {
        if let NoteKind::Checklist { items } = self {
            items.sort_by_key(|item| item.checked);
        }
    }
}

/// Schema-v3 serde default: existing (v2/v1) notes were all visible, so the
/// migrated value MUST be true. A bare #[serde(default)] on a bool defaults
/// to false and would hide every migrated note.
fn default_visible() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone)]
pub struct StickyNote {
    pub kind: NoteKind,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub pos: Option<[f32; 2]>,
    #[serde(default)]
    pub size: Option<[f32; 2]>,
    #[serde(default = "default_visible")]
    pub visible: bool,
}

/// Cascade spawn slot: columns are 220px apart, rows 170px, offset from
/// (40, 60). Callers map their key to a column/row pair.
pub fn cascade_grid_pos(col: usize, row: usize) -> [f32; 2] {
    [40.0 + col as f32 * 220.0, 60.0 + row as f32 * 170.0]
}

#[derive(Serialize, Deserialize, Clone)]
pub struct NotesData {
    pub notes: Vec<StickyNote>,
    /// High-water mark: next id to hand out; ALWAYS incremented after use.
    #[serde(default)]
    pub next_id: u64,
}

impl NotesData {
    /// High-water mark: returns current next_id WITHOUT incrementing.
    #[allow(dead_code)] // design-contract accessor; exercised in unit tests
    pub fn peek_next_id(&self) -> u64 {
        self.next_id
    }

    /// Allocates a unique id: returns next_id then increments it.
    /// Never reused within a session, even if the max-id note is deleted.
    pub fn alloc_note_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

impl Default for NotesData {
    fn default() -> Self {
        let mut data = Self {
            notes: Vec::new(),
            next_id: 1,
        };
        let welcome_id = data.alloc_note_id();
        data.notes.push(StickyNote {
            kind: NoteKind::Text {
                content: String::from("Welcome to vantomic!"),
            },
            title: None,
            id: welcome_id,
            pos: None,
            size: None,
            visible: true,
        });
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_data() -> NotesData {
        NotesData {
            notes: Vec::new(),
            next_id: 1,
        }
    }

    #[test]
    fn alloc_note_id_is_monotonic_and_never_reused_after_deletion() {
        let mut data = empty_data();
        let a = data.alloc_note_id();
        let b = data.alloc_note_id();
        assert_eq!((a, b), (1, 2));
        assert_eq!(data.peek_next_id(), 3);

        // Delete the note owning the max id, then allocate again.
        data.notes.retain(|n| n.id != b);
        let c = data.alloc_note_id();
        assert_ne!(c, b);
        assert_eq!(c, 3);
    }

    #[test]
    fn default_welcome_note_uses_counter() {
        let mut data = NotesData::default();
        assert_eq!(data.notes[0].id, 1);
        assert_eq!(data.next_id, 2);
        assert_eq!(data.alloc_note_id(), 2);
    }

    #[test]
    fn next_id_survives_save_load_roundtrip() {
        let mut data = NotesData::default();
        data.alloc_note_id();
        let json = serde_json::to_string(&data).unwrap();
        let reloaded: NotesData = serde_json::from_str(&json).unwrap();
        assert_eq!(reloaded.peek_next_id(), data.peek_next_id());
    }

    #[test]
    fn cascade_grid_pos_matches_spawn_layout() {
        assert_eq!(cascade_grid_pos(0, 0), [40.0, 60.0]);
        assert_eq!(cascade_grid_pos(1, 0), [260.0, 60.0]);
        assert_eq!(cascade_grid_pos(3, 0), [700.0, 60.0]);
        assert_eq!(cascade_grid_pos(0, 1), [40.0, 230.0]);
        assert_ne!(cascade_grid_pos(3, 5), cascade_grid_pos(2, 5));
    }

    #[test]
    fn schema_v2_json_without_visible_migrates_to_visible_true() {
        let v2 = r#"{"notes":[{"kind":{"Text":{"content":"hi"}},"title":null,"id":1,"pos":[10.0,20.0],"size":null}]}"#;
        let data: NotesData = serde_json::from_str(v2).unwrap();
        assert_eq!(data.notes.len(), 1);
        assert!(data.notes[0].visible, "v2 note lacking `visible` must load visible (implicit migration)");
    }

    #[test]
    fn schema_v3_roundtrip_preserves_visible_false() {
        let data = NotesData {
            notes: vec![StickyNote {
                kind: NoteKind::Text {
                    content: String::new(),
                },
                title: None,
                id: 1,
                pos: None,
                size: None,
                visible: false,
            }],
            next_id: 2,
        };
        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("\"visible\":false"));
        let reloaded: NotesData = serde_json::from_str(&json).unwrap();
        assert!(!reloaded.notes[0].visible);
    }
}
