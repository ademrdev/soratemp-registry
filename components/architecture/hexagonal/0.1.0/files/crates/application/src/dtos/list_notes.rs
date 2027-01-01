//! List-notes query and result.

use crate::dtos::NoteResult;

/// Query: list notes, newest first. No parameters yet; the
/// type exists so pagination/filtering can be added without
/// changing the use-case signature shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListNotesQuery;

/// Result of listing notes, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListNotesResult {
    /// The notes, newest first.
    pub notes: Vec<NoteResult>,
}
