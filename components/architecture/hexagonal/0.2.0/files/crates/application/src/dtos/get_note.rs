//! Get-note query.

use domain::NoteId;

/// Query: fetch one note by id. The id is already a validated
/// domain value; adapters parse their wire id into it (an
/// unparsable id names no note).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetNoteQuery {
    /// The note to fetch.
    pub id: NoteId,
}
