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

#[derive(Serialize, Deserialize, Clone)]
pub struct StickyNote {
    pub kind: NoteKind,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct NotesData {
    pub notes: Vec<StickyNote>,
}

impl Default for NotesData {
    fn default() -> Self {
        Self {
            notes: vec![StickyNote {
                kind: NoteKind::Text {
                    content: String::from("Welcome to vantomic!"),
                },
                title: None,
            }],
        }
    }
}
