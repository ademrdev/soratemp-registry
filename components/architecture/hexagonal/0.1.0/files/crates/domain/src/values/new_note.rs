//! The `NewNote` value object: validated note content.

use crate::errors::InvalidNote;
use crate::values::{NoteBody, NoteTitle};

/// Validated input for creating or replacing a note.
///
/// Constructing a `NewNote` is the single validation gate: the
/// application and adapters only ever see valid titles and
/// bodies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewNote {
    /// The validated title.
    pub title: NoteTitle,
    /// The validated body.
    pub body: NoteBody,
}

impl NewNote {
    /// Validates raw title and body text into a `NewNote`.
    ///
    /// The title is validated first; callers that need every
    /// field error at once (for example an HTTP form) should
    /// validate [`NoteTitle`] and [`NoteBody`] separately and
    /// then use [`NewNote::from_parts`].
    ///
    /// # Errors
    ///
    /// Returns the first [`InvalidNote`] encountered.
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Result<Self, InvalidNote> {
        Ok(Self {
            title: NoteTitle::new(title)?,
            body: NoteBody::new(body)?,
        })
    }

    /// Assembles a `NewNote` from already-validated parts.
    #[must_use]
    pub const fn from_parts(title: NoteTitle, body: NoteBody) -> Self {
        Self { title, body }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_note_validates_title_before_body() {
        let err = NewNote::new("", "a".repeat(10_001)).unwrap_err();
        assert_eq!(err, InvalidNote::TitleEmpty);
    }

    #[test]
    fn new_note_from_parts_keeps_values() {
        let note = NewNote::from_parts(
            NoteTitle::new("Title").unwrap(),
            NoteBody::new("Body").unwrap(),
        );
        assert_eq!(note.title.as_str(), "Title");
        assert_eq!(note.body.as_str(), "Body");
    }
}
