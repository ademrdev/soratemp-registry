//! Create-note command and result.

use domain::NoteCreated;

use crate::dtos::NoteResult;

/// Command: create a note from raw title/body input.
/// Validated into domain values by the use case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateNoteCommand {
    /// Raw note title (1-200 characters after trimming).
    pub title: String,
    /// Raw note body (at most 10,000 characters; may be empty).
    pub body: String,
}

/// Result of creating a note: the stored note plus the domain
/// event recording the creation, for callers that publish or
/// audit domain facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateNoteResult {
    /// The created note.
    pub note: NoteResult,
    /// The `NoteCreated` domain event.
    pub event: NoteCreated,
}
