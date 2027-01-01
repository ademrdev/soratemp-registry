//! Delete-note command and result.

use domain::NoteId;

/// Command: delete one note by id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeleteNoteCommand {
    /// The note to delete.
    pub id: NoteId,
}

/// Result of deleting a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeleteNoteResult {
    /// The deleted note's id.
    pub id: NoteId,
}
