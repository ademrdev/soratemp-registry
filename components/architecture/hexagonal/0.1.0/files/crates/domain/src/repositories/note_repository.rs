//! The `NoteRepository` contract.

use crate::BoxFuture;
use crate::entities::Note;
use crate::repositories::RepositoryError;
use crate::values::{NewNote, NoteId};

/// Storage for notes.
///
/// Implementations must return notes newest first from
/// [`NoteRepository::list_notes`] (creation time descending,
/// id descending as the tiebreak, so ordering is deterministic
/// even within one second). Each method is atomic: one call is
/// one transaction in the adapter.
///
/// Methods are plain functions returning [`BoxFuture`] — no
/// `async-trait`, no hidden lifetimes. Implementations write
/// `Box::pin(async move { ... })`.
// Explicit lifetimes are deliberate in port signatures: no
// hidden lifetimes, and IDE completion shows the borrowing.
#[allow(clippy::elidable_lifetime_names)]
pub trait NoteRepository: Send + Sync {
    /// Stores a new note and returns it with its generated id
    /// and timestamps.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::AlreadyExists`] on a known
    /// uniqueness conflict, or another [`RepositoryError`] when
    /// storage fails.
    fn create_note<'a>(&'a self, input: NewNote) -> BoxFuture<'a, Result<Note, RepositoryError>>;

    /// Lists all notes, newest first.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError`] when storage fails.
    fn list_notes<'a>(&'a self) -> BoxFuture<'a, Result<Vec<Note>, RepositoryError>>;

    /// Fetches one note by id, or `None` when it does not
    /// exist. Absence is a normal answer here, never
    /// [`RepositoryError::NotFound`]; the use case decides
    /// whether `None` is an error.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError`] when storage fails.
    fn get_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<Option<Note>, RepositoryError>>;

    /// Replaces a note's title and body, returning the stored
    /// note. This is a must-exist write.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::NotFound`] when the note does
    /// not exist, [`RepositoryError::Conflict`] on a state
    /// conflict, or another [`RepositoryError`] when storage
    /// fails.
    fn update_note<'a>(
        &'a self,
        id: NoteId,
        input: NewNote,
    ) -> BoxFuture<'a, Result<Note, RepositoryError>>;

    /// Deletes a note, returning whether a note was deleted.
    ///
    /// Deleting a missing note is not an error; it returns
    /// `false` so callers decide whether absence matters.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError`] when storage fails.
    fn delete_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<bool, RepositoryError>>;
}
