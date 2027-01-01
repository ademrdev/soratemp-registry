//! Update-note command.

use domain::NoteId;

/// Command: replace a note's title and body from raw input.
/// Validated into domain values by the use case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateNoteCommand {
    /// The note to replace.
    pub id: NoteId,
    /// Raw new title (1-200 characters after trimming).
    pub title: String,
    /// Raw new body (at most 10,000 characters; may be empty).
    pub body: String,
}
