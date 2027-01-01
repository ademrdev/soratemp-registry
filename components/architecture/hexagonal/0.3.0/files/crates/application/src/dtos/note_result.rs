//! The `NoteResult` output model.

use domain::Note;

/// A note as use cases return it: plain values in application
/// terms, mapped from the domain entity. Driving adapters map
/// this to their wire/output shape; domain entities are never
/// serialised directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteResult {
    /// Note identifier.
    pub id: i64,
    /// Note title (trimmed, as stored).
    pub title: String,
    /// Note body, verbatim.
    pub body: String,
    /// Creation time, Unix seconds.
    pub created_at_unix: i64,
    /// Last update time, Unix seconds.
    pub updated_at_unix: i64,
}

impl From<Note> for NoteResult {
    fn from(note: Note) -> Self {
        Self {
            id: note.id.get(),
            title: note.title.into_string(),
            body: note.body.into_string(),
            created_at_unix: note.created_at_unix,
            updated_at_unix: note.updated_at_unix,
        }
    }
}

impl From<&Note> for NoteResult {
    fn from(note: &Note) -> Self {
        Self {
            id: note.id.get(),
            title: note.title.as_str().to_owned(),
            body: note.body.as_str().to_owned(),
            created_at_unix: note.created_at_unix,
            updated_at_unix: note.updated_at_unix,
        }
    }
}

#[cfg(test)]
mod tests {
    use domain::{NoteBody, NoteId, NoteTitle};

    use super::*;

    #[test]
    fn note_maps_to_plain_result_values() {
        let note = Note {
            id: NoteId::new(3).unwrap(),
            title: NoteTitle::new(" Title ").unwrap(),
            body: NoteBody::new("Body").unwrap(),
            created_at_unix: 10,
            updated_at_unix: 20,
        };
        let result = NoteResult::from(&note);
        assert_eq!(result.id, 3);
        assert_eq!(result.title, "Title");
        assert_eq!(result.body, "Body");
        assert_eq!(NoteResult::from(note), result);
    }
}
