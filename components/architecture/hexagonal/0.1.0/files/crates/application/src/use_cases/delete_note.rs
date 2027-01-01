//! The delete-note use case.

use std::sync::Arc;

use domain::NoteRepository;

use crate::dtos::{DeleteNoteCommand, DeleteNoteResult};
use crate::{Actor, AppError};

/// Deletes a note. The driving port for deleting a note.
#[derive(Debug)]
pub struct DeleteNote<R> {
    repository: Arc<R>,
}

impl<R: NoteRepository> DeleteNote<R> {
    /// Creates the use case over a shared repository.
    pub fn new(repository: Arc<R>) -> Self {
        Self { repository }
    }

    /// Deletes a note for `actor`. The repository reports
    /// whether a row was deleted; this use case decides
    /// absence is an error.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::NotFound`] when the note does not
    /// exist, or a mapped repository error when storage fails.
    pub async fn execute(
        &self,
        actor: &Actor,
        command: DeleteNoteCommand,
    ) -> Result<DeleteNoteResult, AppError> {
        let _ = actor;
        let deleted = self
            .repository
            .delete_note(command.id)
            .await
            .map_err(|error| {
                AppError::from_repository(error, "note", Some(command.id.to_string()), "id")
            })?;
        if deleted {
            Ok(DeleteNoteResult { id: command.id })
        } else {
            Err(AppError::NotFound {
                entity: "note",
                id: command.id.to_string(),
            })
        }
    }
}
