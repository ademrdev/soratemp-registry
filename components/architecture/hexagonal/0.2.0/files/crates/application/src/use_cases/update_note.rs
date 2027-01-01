//! The update-note use case.

use std::sync::Arc;

use domain::{NewNote, NoteRepository};

use crate::dtos::{NoteResult, UpdateNoteCommand};
use crate::{Actor, AppError};

/// Replaces a note's title and body. The driving port for
/// updating a note.
#[derive(Debug)]
pub struct UpdateNote<R> {
    repository: Arc<R>,
}

impl<R: NoteRepository> UpdateNote<R> {
    /// Creates the use case over a shared repository.
    pub fn new(repository: Arc<R>) -> Self {
        Self { repository }
    }

    /// Replaces a note's title and body for `actor`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Invalid`] when the title/body
    /// violate domain rules, [`AppError::NotFound`] when the
    /// note does not exist, or a mapped repository error when
    /// storage fails.
    pub async fn execute(
        &self,
        actor: &Actor,
        command: UpdateNoteCommand,
    ) -> Result<NoteResult, AppError> {
        let _ = actor;
        let input = NewNote::new(command.title, command.body)?;
        let note = self
            .repository
            .update_note(command.id, input)
            .await
            .map_err(|error| {
                AppError::from_repository(error, "note", Some(command.id.to_string()), "id")
            })?;
        Ok(NoteResult::from(note))
    }
}
