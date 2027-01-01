//! The `NoteCreated` domain event.

use crate::values::{NoteId, NoteTitle};

/// A note was created.
///
/// Produced by [`Note::created_event`](crate::entities::Note::created_event)
/// and returned in the create-note use case result, so callers
/// that publish or audit domain facts have a typed event
/// instead of re-deriving one from the stored note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteCreated {
    /// The created note's identifier.
    pub note_id: NoteId,
    /// The created note's title, at creation time.
    pub title: NoteTitle,
    /// Creation time, Unix seconds.
    pub created_at_unix: i64,
}
