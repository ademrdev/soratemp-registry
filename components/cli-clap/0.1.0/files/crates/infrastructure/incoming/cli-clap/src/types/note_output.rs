//! Terminal rendering of a note result.

use application::dtos::NoteResult;

/// Renders one note for terminal output.
pub(crate) fn format_note(note: &NoteResult) -> String {
    format!(
        "id: {}\ntitle: {}\nbody: {}\ncreated_at_unix: {}\nupdated_at_unix: {}",
        note.id, note.title, note.body, note.created_at_unix, note.updated_at_unix
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_note_renders_every_field() {
        let note = NoteResult {
            id: 1,
            title: "Hello".to_owned(),
            body: "World".to_owned(),
            created_at_unix: 10,
            updated_at_unix: 20,
        };
        assert_eq!(
            format_note(&note),
            "id: 1\ntitle: Hello\nbody: World\ncreated_at_unix: 10\nupdated_at_unix: 20"
        );
    }
}
