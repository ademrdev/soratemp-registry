//! The get-note use case.

use std::sync::Arc;

use domain::NoteRepository;

use crate::dtos::{GetNoteQuery, NoteResult};
use crate::{Actor, AppError};

/// Fetches one note. The driving port for reading a note.
#[derive(Debug)]
pub struct GetNote<R> {
    repository: Arc<R>,
}

impl<R: NoteRepository> GetNote<R> {
    /// Creates the use case over a shared repository.
    pub fn new(repository: Arc<R>) -> Self {
        Self { repository }
    }

    /// Fetches one note for `actor`. The repository returns
    /// `Option`; this use case decides absence is an error.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::NotFound`] when the note does not
    /// exist, or a mapped repository error when storage fails.
    pub async fn execute(
        &self,
        actor: &Actor,
        query: GetNoteQuery,
    ) -> Result<NoteResult, AppError> {
        let _ = actor;
        let note = self
            .repository
            .get_note(query.id)
            .await
            .map_err(|error| {
                AppError::from_repository(error, "note", Some(query.id.to_string()), "id")
            })?
            .ok_or_else(|| AppError::NotFound {
                entity: "note",
                id: query.id.to_string(),
            })?;
        Ok(NoteResult::from(note))
    }
}
